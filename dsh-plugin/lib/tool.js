/**
 * @xiaohuangbo/dsh-rattle — 工具定义与命令规划（纯逻辑，不导入 DSH 包）
 *
 * buildCommandPlan 把模型给的参数变成一条确定的命令；createRattleTool 把它包成
 * DSH 的 ToolDefinition。两者都可以脱离 DSH 单独测试。
 */
import { join, resolve } from 'node:path'
import { MAX_TIMEOUT_MS } from './core.js'

/** rattle 工具支持的动作。 */
export const ACTIONS = Object.freeze(['status', 'dev', 'build', 'test', 'antt-check'])

/**
 * 把参数变成一条命令计划。
 *
 * @returns {{kind:'status'} | {kind:'run', label:string, command:string, args:string[], cwd:string, timeoutMs:number}}
 */
export function buildCommandPlan(input) {
  const {
    action,
    target = '',
    only = '',
    extraArgs = [],
    repoRoot = '.',
    bazelPath = 'bazel',
    anttPath = 'antt',
    allowUnproved = false,
    timeoutMs = 120000,
  } = input

  if (action === 'status') return { kind: 'status' }

  if (action === 'antt-check') {
    if (target === '') throw new Error('antt-check 需要 target：要检查的 .antt 文件路径')
    return {
      kind: 'run',
      label: `antt check ${target}`,
      command: anttPath,
      args: ['check', resolve(repoRoot, target), ...extraArgs],
      cwd: join(repoRoot, 'antt'),
      timeoutMs,
    }
  }

  if (target === '') throw new Error(`${action} 需要 target：Bazel 目标，例如 //tests/programs/cat.dev`)

  let args
  if (action === 'dev') {
    args = ['run', target]
    if (only !== '') args.push('--', '--only', only)
    args.push(...extraArgs)
  } else if (action === 'build') {
    args = ['build', target, ...extraArgs]
    if (allowUnproved && !args.includes('--unproved')) args.push('--unproved')
  } else if (action === 'test') {
    args = ['test', target, ...extraArgs]
  } else {
    throw new Error(`未知动作：${action}`)
  }

  return {
    kind: 'run',
    label: `${bazelPath} ${args.join(' ')}`,
    command: bazelPath,
    args,
    cwd: join(repoRoot, 'rattle'),
    timeoutMs,
  }
}

/** 构造 rattle 工具定义；execute 委托给 service.executeRattle。 */
export function createRattleTool(service) {
  return {
    name: 'rattle',
    description:
      '在 Rattle 仓库里运行工具链命令：探测工具链状态、跑证明/dev 循环、构建、测试、检查 AnTT 文件。' +
      '所有命令都在仓库根下执行，带超时与取消；输出过长会被截断。' +
      'dev 动作对应 bazel run //PKG:NAME.dev（技能里描述的证明循环）；antt-check 对应 antt check <文件>。' +
      '证明循环：改完 .rt / specs / proofs 后运行 dev，输出会逐条列出 open goal 与可粘贴的事实名，照着补证明，直到 bazel build 退出码为 0；不要靠削弱契约或加 unproved 来「通过」。',
    parameters: {
      type: 'object',
      properties: {
        action: {
          type: 'string',
          enum: [...ACTIONS],
          description: '要执行的动作。status=探测工具链；dev=证明/dev 循环；build=构建；test=测试；antt-check=检查 AnTT 文件。',
        },
        target: {
          type: 'string',
          description: 'Bazel 目标（如 //tests/programs/cat.dev）或 antt-check 的文件路径。status 不需要。',
        },
        only: {
          type: 'string',
          description: '仅 dev 动作：只运行名字以该前缀开头的函数，等价于追加 -- --only PREFIX。',
        },
        workdir: {
          type: 'string',
          description: '可选工作目录；缺省为会话工作目录，并向上查找 Rattle 仓库根。',
        },
        timeout_ms: {
          type: 'number',
          description: `可选超时（毫秒），上限 ${MAX_TIMEOUT_MS}；缺省用插件配置。`,
        },
        extra_args: {
          type: 'array',
          items: { type: 'string' },
          description: '附加参数，原样追加到命令末尾。',
        },
      },
      required: ['action'],
    },
    output: {
      schema: { type: 'string' },
      render: (_args, value) => [{ type: 'text', text: String(value) }],
    },
    execute: async (args, exec) => service.executeRattle(args, exec),
  }
}
