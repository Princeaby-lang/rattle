/**
 * @xiaohuangbo/dsh-rattle — DeepSeek Harness 的 Rattle 插件（Host 半部分）
 *
 * 做三件事：
 *   1. 把仓库自带的 rattle / antt 两个 Agent Skill 注册进 DSH 的技能注册表；
 *   2. 注册一个模型工具 `rattle`，用来驱动 Bazel / AnTT / Rattle 编译器
 *      （status / dev / build / test / antt-check 五个动作）；
 *   3. 通过 Typert Remote 把 getConfig / update / status 暴露给网页设置页与状态面板。
 *
 * 设计约束：
 *   - 技能与工具都注册在「调用方上下文」上，插件卸载即回收；
 *   - 所有外部命令都有超时、输出上限与取消信号，绝不无限挂起；
 *   - 任何一步失败只降级该步，不影响 DSH 启动。
 */
import { existsSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import z from '@deepseek-ai/schemastery'
import { TypertRemoteService } from '@deepseek-ai/dsh-typert-protocol'
import {
  DEFAULT_TIMEOUT_MS,
  MAX_TIMEOUT_MS,
  cfgValue,
  findRepoRoot,
  parseFrontmatter,
  probeExecutable,
  renderResult,
  runCommand,
  sanitizePatch,
} from './lib/core.js'
import { buildCommandPlan, createRattleTool } from './lib/tool.js'

/** typert Remote 方法标记键（与 @deepseek-ai/dsh-typert-protocol 内部一致）。 */
const REMOTE_METHOD_DESCRIPTOR = '@deepseek-ai/dsh-typert-protocol/remote-methods'
/** 插件包名，用于 remote 贡献与配置条目匹配。 */
const PACKAGE_NAME = '@xiaohuangbo/dsh-rattle'
/** 插件条目 id（cordis.patch.yml 里的 id）。 */
const ENTRY_ID = 'dsh-rattle'
/** 插件包目录。 */
const PACKAGE_DIR = dirname(fileURLToPath(import.meta.url))
const SKILLS_DIR = join(PACKAGE_DIR, 'skills')

/** 插件配置。全部字段 volatile：设置页改动即时生效，无需重启。 */
export const Config = z.object({
  repoRoot: z.string().default('').volatile().description(
    'Rattle 仓库根目录（同时含 rattle/ 与 antt/ 的那一层）。留空则从会话工作目录向上自动查找。',
  ),
  bazelPath: z.string().default('bazel').volatile().description(
    'bazel 可执行文件。默认 bazel（从 PATH 查找）；也可写绝对路径，例如 /usr/local/bin/bazel。',
  ),
  anttPath: z.string().default('').volatile().description(
    'antt 可执行文件。留空则依次尝试 <仓库根>/antt/target/release/antt 与 PATH 中的 antt。',
  ),
  rattlePath: z.string().default('').volatile().description(
    'rattle 可执行文件。留空则使用 <仓库根>/rattle/build/rattle（需先完成自举）。',
  ),
  defaultTimeoutMs: z.number().default(DEFAULT_TIMEOUT_MS).volatile().description(
    '工具默认超时（毫秒）。默认 120000（2 分钟）。',
  ),
  maxTimeoutMs: z.number().default(MAX_TIMEOUT_MS).volatile().description(
    '工具允许的最大超时（毫秒）。默认 1800000（30 分钟）。',
  ),
  allowUnproved: z.boolean().default(false).volatile().description(
    '是否允许在 build 动作里追加 --unproved（跳过证明，最快但不提供任何保证）。默认关闭。',
  ),
  language: z.union(['auto', 'zh', 'en']).default('auto').volatile().description(
    '插件界面语言。auto=跟随 DSH 当前语言；zh=简体中文；en=English。',
  ),
})

export class RattleService extends TypertRemoteService {
  static Config = Config

  constructor(ctx, config) {
    super(ctx, ENTRY_ID)
    this.config = config ?? {}

    // 1) 技能：rattle / antt（可选服务，缺了只降级技能）
    ctx.inject(['skills'], (scope) => this.registerSkills(scope))

    // 2) 模型工具 rattle（可选服务）
    ctx.inject(['tools'], () => {
      const tools = ctx.get('tools')
      return tools === undefined ? undefined : tools.register(this.rattleTool())
    })

    // 3) 设置页：用 Config schema 自动生成一页（可选服务）
    ctx.inject(['settings'], (scope) => scope.settings.configure({ auto: true }, this.ctx.fiber))

    // 4) 卸载清理
    ctx.effect(() => () => { this.disposed = true }, `${PACKAGE_NAME}: dispose`)
  }

  /* ============================ 实时配置 ============================ */

  get cfgRepoRoot() { return String(cfgValue(this.config?.repoRoot) ?? '') }
  get cfgBazelPath() { return String(cfgValue(this.config?.bazelPath) ?? '') || 'bazel' }
  get cfgAnttPath() { return String(cfgValue(this.config?.anttPath) ?? '') }
  get cfgRattlePath() { return String(cfgValue(this.config?.rattlePath) ?? '') }
  get cfgLanguage() {
    const value = cfgValue(this.config?.language)
    return value === 'zh' || value === 'en' ? value : 'auto'
  }
  get cfgAllowUnproved() { return cfgValue(this.config?.allowUnproved) === true }
  get cfgDefaultTimeoutMs() {
    const value = cfgValue(this.config?.defaultTimeoutMs)
    return typeof value === 'number' && Number.isFinite(value) && value > 0 ? Math.round(value) : DEFAULT_TIMEOUT_MS
  }
  get cfgMaxTimeoutMs() {
    const value = cfgValue(this.config?.maxTimeoutMs)
    return typeof value === 'number' && Number.isFinite(value) && value > 0 ? Math.round(value) : MAX_TIMEOUT_MS
  }

  /* ============================ 路径解析 ============================ */

  /** 会话工作目录（取不到就退回进程 cwd）。 */
  sessionCwd(exec) {
    try {
      const agent = exec?.agent
      if (agent === undefined) return undefined
      const workingDirectory = this.ctx.get('workingDirectory')
      if (workingDirectory === undefined) return undefined
      return workingDirectory.get(agent.session)
    } catch {
      return undefined
    }
  }

  /** 解析仓库根：显式配置 > 会话目录向上查找 > 进程 cwd。 */
  resolveRepoRoot(exec, explicit) {
    const configured = String(explicit ?? '').trim() !== '' ? String(explicit).trim() : this.cfgRepoRoot
    if (configured !== '') return resolve(configured)
    const cwd = this.sessionCwd(exec) ?? process.cwd()
    return findRepoRoot(cwd) ?? cwd
  }

  /** antt 可执行文件：配置 > 仓库内构建产物 > PATH。 */
  resolveAntt(repoRoot) {
    if (this.cfgAnttPath !== '') return this.cfgAnttPath
    const built = join(repoRoot, 'antt', 'target', 'release', 'antt')
    return existsSync(built) ? built : 'antt'
  }

  /** rattle 可执行文件：配置 > 仓库内构建产物。 */
  resolveRattle(repoRoot) {
    if (this.cfgRattlePath !== '') return this.cfgRattlePath
    return join(repoRoot, 'rattle', 'build', 'rattle')
  }

  /* ============================ 技能 ============================ */

  /** 把包内的 rattle / antt 技能注册进技能注册表。 */
  registerSkills(scope) {
    const disposers = []
    for (const dir of ['rattle', 'antt']) {
      const base = join(SKILLS_DIR, dir)
      const file = join(base, 'SKILL.md')
      if (!existsSync(file)) continue
      let parsed
      try {
        parsed = parseFrontmatter(readFileSync(file, 'utf8'))
      } catch (error) {
        console.error(`[${PACKAGE_NAME}] 读取技能 ${dir} 失败：`, error)
        continue
      }
      const name = parsed.data.name ?? dir
      const description = parsed.data.description ?? ''
      if (name === '' || description === '') continue
      try {
        disposers.push(scope.skills.register({
          name,
          description,
          ...(parsed.data.whenToUse === undefined ? {} : { whenToUse: parsed.data.whenToUse }),
          content: parsed.body,
          source: 'bundled',
          path: file,
          resourceBase: { kind: 'directory', path: base },
        }))
      } catch (error) {
        console.error(`[${PACKAGE_NAME}] 注册技能 ${name} 失败：`, error)
      }
    }
    return () => { for (const dispose of disposers) { try { dispose() } catch { /* 忽略 */ } } }
  }

  /* ============================ 工具链探测 ============================ */

  /** 探测工具链状态（设置页与 status 动作用）。 */
  probe(exec, explicitRoot) {
    const repoRoot = this.resolveRepoRoot(exec, explicitRoot)
    const bazel = probeExecutable(this.cfgBazelPath, ['--version'], join(repoRoot, 'rattle'))
    const antt = probeExecutable(this.resolveAntt(repoRoot), ['--version'], repoRoot)
    const rattlePath = this.resolveRattle(repoRoot)
    let rattleBuilt = false
    try { rattleBuilt = statSync(rattlePath).isFile() } catch { rattleBuilt = false }
    const rattle = {
      command: rattlePath,
      path: rattlePath,
      ok: rattleBuilt,
      built: rattleBuilt,
      version: undefined,
      error: rattleBuilt ? undefined : '未找到 rattle 可执行文件（需先 ./bootstrap.sh 或 bazel build）',
    }
    const notes = []
    if (!bazel.ok) notes.push('未找到 bazel：请先安装 Bazelisk 并确保它在 PATH 中。')
    if (!antt.ok) notes.push('未找到 antt：请在 antt/ 下运行 cargo build --release -p antt，或配置 anttPath。')
    if (!rattleBuilt) notes.push('未找到 build/rattle：请先运行 ./bootstrap.sh 完成自举。')
    return { repoRoot, bazel, antt, rattle, ready: bazel.ok, notes }
  }

  /** 把探测结果渲染成给人/模型看的文本。 */
  renderProbe(probe) {
    const mark = (ok) => (ok ? '✅' : '❌')
    const lines = [
      `仓库根：${probe.repoRoot}`,
      `${mark(probe.bazel.ok)} bazel：${probe.bazel.path}${probe.bazel.version === undefined ? '' : `（${probe.bazel.version}）`}`,
      `${mark(probe.antt.ok)} antt：${probe.antt.path}${probe.antt.version === undefined ? '' : `（${probe.antt.version}）`}`,
      `${mark(probe.rattle.ok)} rattle：${probe.rattle.path}${probe.rattle.ok ? '' : '（尚未构建）'}`,
    ]
    if (probe.notes.length > 0) lines.push('', '提示：', ...probe.notes.map((note) => `- ${note}`))
    return lines.join('\n')
  }

  /* ============================ 模型工具 ============================ */

  /** 模型工具 rattle：驱动 Bazel / AnTT / Rattle 编译器。 */
  rattleTool() {
    return createRattleTool(this)
  }

  async executeRattle(args, exec) {
    const repoRoot = this.resolveRepoRoot(exec, args?.workdir)
    const extraArgs = Array.isArray(args?.extra_args) ? args.extra_args.map((value) => String(value)) : []
    const timeoutMs = Math.min(
      Math.max(Number(args?.timeout_ms) || this.cfgDefaultTimeoutMs, 1000),
      this.cfgMaxTimeoutMs,
    )
    const plan = buildCommandPlan({
      action: String(args?.action ?? ''),
      target: String(args?.target ?? '').trim(),
      only: String(args?.only ?? '').trim(),
      extraArgs,
      repoRoot,
      bazelPath: this.cfgBazelPath,
      anttPath: this.resolveAntt(repoRoot),
      allowUnproved: this.cfgAllowUnproved,
      timeoutMs,
    })
    if (plan.kind === 'status') return this.renderProbe(this.probe(exec, args?.workdir))
    const result = await runCommand({
      command: plan.command,
      args: plan.args,
      cwd: plan.cwd,
      timeoutMs: plan.timeoutMs,
      signal: exec?.signal,
    })
    return renderResult(plan.label, result)
  }

  /* ============================ Remote 方法（Client → Host） ============================ */

  /** 读取当前配置（网页设置页用）。 */
  getConfig() {
    return {
      repoRoot: this.cfgRepoRoot,
      bazelPath: this.cfgBazelPath,
      anttPath: this.cfgAnttPath,
      rattlePath: this.cfgRattlePath,
      defaultTimeoutMs: this.cfgDefaultTimeoutMs,
      maxTimeoutMs: this.cfgMaxTimeoutMs,
      allowUnproved: this.cfgAllowUnproved,
      language: this.cfgLanguage,
    }
  }

  /** 校验并写回配置（经 configEditor 写进 profile patch；volatile 字段即时生效）。 */
  async update(patch) {
    const next = sanitizePatch(patch)
    if (Object.keys(next).length === 0) throw new Error('patch 里没有可识别的配置字段')
    const editor = this.ctx.get('configEditor')
    if (editor === undefined) throw new Error('当前 profile 无法保存配置')
    const entry = this.resolveEntry(editor)
    if (entry === undefined) throw new Error(`找不到 ${ENTRY_ID} 的配置条目`)
    await editor.edit(entry, (current) => ({ ...current, ...next }))
    return { ...this.getConfig(), ...next }
  }

  /** 在 profile 的可寻址条目里找到本插件自己那一行。 */
  resolveEntry(editor) {
    let entries = []
    try {
      entries = typeof editor.entries === 'function' ? editor.entries() : []
    } catch {
      return undefined
    }
    return entries.find((candidate) => {
      const id = String(candidate?.options?.id ?? '')
      const name = String(candidate?.options?.name ?? '')
      return id === ENTRY_ID || name.includes(PACKAGE_NAME)
    })
  }

  /** 工具链状态（网页状态面板轮询用）。 */
  status() {
    try {
      return { ok: true, value: this.probe(undefined, undefined) }
    } catch (error) {
      return { ok: false, error: String(error) }
    }
  }
}

// 声明 Client 可调用的 Remote 方法（网关的 SRC 发现依赖该标记）。
Object.defineProperty(RattleService.prototype, REMOTE_METHOD_DESCRIPTOR, {
  configurable: true,
  value: Object.freeze({
    version: 1,
    methods: Object.freeze([
      Object.freeze({ method: 'getConfig', invocation: Object.freeze({ kind: 'direct' }) }),
      Object.freeze({ method: 'update', invocation: Object.freeze({ kind: 'direct' }) }),
      Object.freeze({ method: 'status', invocation: Object.freeze({ kind: 'direct' }) }),
    ]),
  }),
})

export default RattleService
