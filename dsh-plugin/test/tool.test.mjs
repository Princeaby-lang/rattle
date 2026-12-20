/**
 * 工具定义与命令规划测试：不依赖 DSH 运行时。
 * 运行：node test/tool.test.mjs
 */
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'
import { ACTIONS, buildCommandPlan, createRattleTool } from '../lib/tool.js'

const here = dirname(fileURLToPath(import.meta.url))
const pluginDir = join(here, '..')

let passed = 0
function test(name, fn) {
  fn()
  passed += 1
  console.log(`ok - ${name}`)
}

const base = { repoRoot: '/repo', bazelPath: 'bazel', anttPath: '/repo/antt/target/release/antt', timeoutMs: 5000 }

test('status 不产生命令', () => {
  assert.deepEqual(buildCommandPlan({ ...base, action: 'status' }), { kind: 'status' })
})

test('dev 生成 bazel run', () => {
  const plan = buildCommandPlan({ ...base, action: 'dev', target: '//tests/programs/cat.dev' })
  assert.equal(plan.kind, 'run')
  assert.equal(plan.command, 'bazel')
  assert.deepEqual(plan.args, ['run', '//tests/programs/cat.dev'])
  assert.equal(plan.cwd, '/repo/rattle')
})

test('dev 的 only 追加 -- --only', () => {
  const plan = buildCommandPlan({ ...base, action: 'dev', target: '//a:b.dev', only: 'find' })
  assert.deepEqual(plan.args, ['run', '//a:b.dev', '--', '--only', 'find'])
})

test('build 默认不带 --unproved', () => {
  const plan = buildCommandPlan({ ...base, action: 'build', target: '//library/core' })
  assert.deepEqual(plan.args, ['build', '//library/core'])
})

test('build 在允许时追加 --unproved', () => {
  const plan = buildCommandPlan({ ...base, action: 'build', target: '//library/core', allowUnproved: true })
  assert.deepEqual(plan.args, ['build', '//library/core', '--unproved'])
})

test('build 不重复追加 --unproved', () => {
  const plan = buildCommandPlan({ ...base, action: 'build', target: '//x', allowUnproved: true, extraArgs: ['--unproved'] })
  assert.deepEqual(plan.args, ['build', '//x', '--unproved'])
})

test('test 生成 bazel test', () => {
  const plan = buildCommandPlan({ ...base, action: 'test', target: '//tests/runner/stack:stack_test' })
  assert.deepEqual(plan.args, ['test', '//tests/runner/stack:stack_test'])
})

test('antt-check 用 antt 并切到 antt 目录', () => {
  const plan = buildCommandPlan({ ...base, action: 'antt-check', target: 'src/Foo.antt' })
  assert.equal(plan.command, '/repo/antt/target/release/antt')
  assert.deepEqual(plan.args, ['check', '/repo/src/Foo.antt'])
  assert.equal(plan.cwd, '/repo/antt')
})

test('缺少 target 时抛错', () => {
  assert.throws(() => buildCommandPlan({ ...base, action: 'dev' }), /需要 target/)
  assert.throws(() => buildCommandPlan({ ...base, action: 'antt-check' }), /需要 target/)
})

test('未知动作抛错', () => {
  assert.throws(() => buildCommandPlan({ ...base, action: 'nope', target: '//x' }), /未知动作/)
})

test('extra_args 原样追加', () => {
  const plan = buildCommandPlan({ ...base, action: 'test', target: '//x', extraArgs: ['--test_output=errors'] })
  assert.deepEqual(plan.args, ['test', '//x', '--test_output=errors'])
})

test('createRattleTool 产出合法的 ToolDefinition', () => {
  const service = { executeRattle: async () => 'ok' }
  const tool = createRattleTool(service)
  assert.equal(tool.name, 'rattle')
  assert.ok(tool.description.length > 20)
  assert.equal(tool.parameters.type, 'object')
  assert.deepEqual(tool.parameters.required, ['action'])
  assert.deepEqual(tool.parameters.properties.action.enum, [...ACTIONS])
  assert.equal(tool.output.schema.type, 'string')
  const blocks = tool.output.render({}, 'hello')
  assert.deepEqual(blocks, [{ type: 'text', text: 'hello' }])
})

test('createRattleTool 的 execute 委托给 service', async () => {
  const service = { executeRattle: async (args) => `got:${args.action}` }
  const tool = createRattleTool(service)
  assert.equal(await tool.execute({ action: 'status' }, {}), 'got:status')
})

test('技能文件存在', () => {
  for (const dir of ['rattle', 'antt']) {
    const file = join(pluginDir, 'skills', dir, 'SKILL.md')
    assert.ok(file.length > 0)
  }
})

console.log(`\n${passed} passed`)
