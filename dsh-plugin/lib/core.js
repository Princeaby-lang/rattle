/**
 * @xiaohuangbo/dsh-rattle — 纯逻辑辅助函数
 *
 * 这个模块不导入任何 DSH 包，因此可以单独用 `node test/*.mjs` 测试。
 * Host 半部分（index.js）从这里取用解析、路径、命令执行与配置校验逻辑。
 */
import { spawn, spawnSync } from 'node:child_process'
import { existsSync, readdirSync, statSync } from 'node:fs'
import { dirname, isAbsolute, join, resolve } from 'node:path'

/** 单次命令输出上限（字符），超出截断并加提示。 */
export const MAX_OUTPUT_CHARS = 200000
/** 默认与最大超时。 */
export const DEFAULT_TIMEOUT_MS = 120000
export const MAX_TIMEOUT_MS = 1800000

/** 把 cordis 的 volatile 配置字段解包成普通值。 */
export function cfgValue(value) {
  return value !== null && typeof value === 'object' && typeof value.get === 'function' ? value.get() : value
}

/** 解析 SKILL.md 的 YAML frontmatter，返回 { data, body }。 */
export function parseFrontmatter(raw) {
  const text = String(raw).replace(/^\uFEFF/, '')
  if (!text.startsWith('---')) return { data: {}, body: text }
  const end = text.indexOf('\n---', 3)
  if (end < 0) return { data: {}, body: text }
  const head = text.slice(3, end)
  const body = text.slice(end + 4).replace(/^\r?\n/, '')
  const data = {}
  for (const line of head.split(/\r?\n/)) {
    const match = /^([A-Za-z][A-Za-z0-9_-]*):\s*(.*)$/.exec(line)
    if (match === null) continue
    const value = match[2].trim()
    if (value !== '') data[match[1]] = value.replace(/^["']|["']$/g, '')
  }
  return { data, body }
}

/** 截断超长输出。 */
export function clip(text, limit = MAX_OUTPUT_CHARS) {
  const value = String(text ?? '')
  if (value.length <= limit) return value
  return `${value.slice(0, limit)}\n… [输出已截断，共 ${value.length} 字符]`
}

/** 一个目录是否同时含 rattle/ 与 antt/（即 Rattle 仓库根）。 */
function isRepoRoot(dir) {
  return existsSync(join(dir, 'rattle', 'README.md')) && existsSync(join(dir, 'antt', 'README.md'))
}

/**
 * 寻找 Rattle 仓库根。
 *
 * 先沿 start 向上找；找不到时再看 start 的直接子目录——会话工作目录常常是
 * 仓库的父目录（例如 ~/workspace 下有 rattle_for_deepseek_harness），
 * 此时只有唯一匹配才采用，避免猜错。
 */
export function findRepoRoot(start) {
  let dir = start
  for (let depth = 0; depth < 10 && dir; depth += 1) {
    if (isRepoRoot(dir)) return dir
    const parent = dirname(dir)
    if (parent === dir) break
    dir = parent
  }
  try {
    const matches = readdirSync(start, { withFileTypes: true })
      .filter((entry) => entry.isDirectory() && isRepoRoot(join(start, entry.name)))
      .map((entry) => join(start, entry.name))
    if (matches.length === 1) return matches[0]
  } catch { /* 目录不可读时忽略 */ }
  return undefined
}

/** 同步探测（只用于 status，不用于真正的构建）。 */
export function runCommandSync(command, args, cwd) {
  try {
    const result = spawnSync(command, args, { encoding: 'utf8', timeout: 15000, cwd })
    return {
      code: result.status,
      stdout: result.stdout ?? '',
      stderr: result.stderr ?? '',
      error: result.error === undefined ? undefined : String(result.error),
    }
  } catch (error) {
    return { code: null, stdout: '', stderr: '', error: String(error) }
  }
}

/** 取第一行非空文本。 */
function firstLine(text) {
  return String(text ?? '').split(/\r?\n/).map((line) => line.trim()).find((line) => line !== '')
}

/**
 * 探测一个可执行文件是否存在并取出版本首行。
 *
 * 绝对路径先按文件判断存在性，再照常跑一次 --version；有的程序不支持
 * --version，此时文件存在仍然算就绪，只是没有版本号。
 */
export function probeExecutable(command, versionArgs = ['--version'], cwd) {
  const result = { command, path: command, ok: false, version: undefined, error: undefined }
  let isFile = false
  try {
    if (statSync(command).isFile()) {
      result.path = resolve(command)
      isFile = true
    }
  } catch { /* 不是绝对路径或不存在，继续按 PATH 查找 */ }

  const probe = runCommandSync(result.path, versionArgs, cwd)
  if (probe.error !== undefined) {
    if (isFile) { result.ok = true; return result }
    result.error = probe.error
    return result
  }
  result.ok = isFile || probe.code === 0
  result.version = firstLine(probe.stdout) ?? firstLine(probe.stderr)
  return result
}

/** 运行一条外部命令，带超时、取消与输出上限。 */
export function runCommand({ command, args, cwd, timeoutMs, signal }) {
  return new Promise((settle) => {
    let child
    try {
      child = spawn(command, args, { cwd, shell: false, env: process.env })
    } catch (error) {
      settle({ ok: false, code: null, timedOut: false, error: String(error), stdout: '', stderr: '' })
      return
    }
    let stdout = ''
    let stderr = ''
    let timedOut = false
    let settled = false
    const finish = (result) => {
      if (settled) return
      settled = true
      clearTimeout(timer)
      if (signal !== undefined) signal.removeEventListener('abort', onAbort)
      settle(result)
    }
    const onAbort = () => {
      try { child.kill('SIGKILL') } catch { /* 已退出 */ }
      finish({ ok: false, code: null, timedOut: false, error: 'aborted', stdout: clip(stdout), stderr: clip(stderr) })
    }
    const timer = setTimeout(() => {
      timedOut = true
      try { child.kill('SIGKILL') } catch { /* 已退出 */ }
    }, timeoutMs)
    if (signal !== undefined) {
      if (signal.aborted) { onAbort(); return }
      signal.addEventListener('abort', onAbort, { once: true })
    }
    child.stdout?.on('data', (chunk) => { if (stdout.length < MAX_OUTPUT_CHARS) stdout += chunk })
    child.stderr?.on('data', (chunk) => { if (stderr.length < MAX_OUTPUT_CHARS) stderr += chunk })
    child.on('error', (error) => {
      finish({ ok: false, code: null, timedOut, error: String(error), stdout: clip(stdout), stderr: clip(stderr) })
    })
    child.on('close', (code) => {
      finish({ ok: code === 0 && !timedOut, code, timedOut, stdout: clip(stdout), stderr: clip(stderr) })
    })
  })
}

/** 只保留已知字段并做范围校验。 */
export function sanitizePatch(patch) {
  const next = {}
  if (patch === null || typeof patch !== 'object') return next
  if (typeof patch.repoRoot === 'string') next.repoRoot = patch.repoRoot.trim()
  if (typeof patch.bazelPath === 'string') next.bazelPath = patch.bazelPath.trim() === '' ? 'bazel' : patch.bazelPath.trim()
  if (typeof patch.anttPath === 'string') next.anttPath = patch.anttPath.trim()
  if (typeof patch.rattlePath === 'string') next.rattlePath = patch.rattlePath.trim()
  if (typeof patch.allowUnproved === 'boolean') next.allowUnproved = patch.allowUnproved
  if (patch.language === 'auto' || patch.language === 'zh' || patch.language === 'en') next.language = patch.language
  if (typeof patch.defaultTimeoutMs === 'number' && Number.isFinite(patch.defaultTimeoutMs)) {
    next.defaultTimeoutMs = Math.min(Math.max(Math.round(patch.defaultTimeoutMs), 1000), MAX_TIMEOUT_MS)
  }
  if (typeof patch.maxTimeoutMs === 'number' && Number.isFinite(patch.maxTimeoutMs)) {
    next.maxTimeoutMs = Math.min(Math.max(Math.round(patch.maxTimeoutMs), 1000), MAX_TIMEOUT_MS)
  }
  return next
}

/** 把命令结果渲染成 bounded 文本。 */
export function renderResult(label, result) {
  const head = [`$ ${label}`, `退出码：${result.timedOut ? '超时' : String(result.code)}`]
  if (result.error !== undefined && result.error !== '') head.push(`错误：${result.error}`)
  const body = []
  if (result.stdout !== '') body.push('--- stdout ---', result.stdout)
  if (result.stderr !== '') body.push('--- stderr ---', result.stderr)
  return [...head, ...(body.length > 0 ? ['', ...body] : [])].join('\n')
}

export { isAbsolute, join, resolve }
