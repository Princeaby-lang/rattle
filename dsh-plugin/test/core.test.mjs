/**
 * 纯逻辑测试：不依赖 DSH 运行时。
 * 运行：node test/core.test.mjs
 */
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'
import {
  clip,
  findRepoRoot,
  parseFrontmatter,
  probeExecutable,
  renderResult,
  runCommand,
  sanitizePatch,
} from '../lib/core.js'

const here = dirname(fileURLToPath(import.meta.url))
const pluginDir = join(here, '..')
const repoRoot = join(pluginDir, '..')

let passed = 0
function test(name, fn) {
  fn()
  passed += 1
  console.log(`ok - ${name}`)
}

test('parseFrontmatter 读取 rattle 技能', () => {
  const raw = readFileSync(join(pluginDir, 'skills', 'rattle', 'SKILL.md'), 'utf8')
  const { data, body } = parseFrontmatter(raw)
  assert.equal(data.name, 'rattle')
  assert.match(data.description, /Rattle/)
  assert.ok(body.length > 1000)
  assert.ok(!body.startsWith('---'))
})

test('parseFrontmatter 读取 antt 技能', () => {
  const raw = readFileSync(join(pluginDir, 'skills', 'antt', 'SKILL.md'), 'utf8')
  const { data, body } = parseFrontmatter(raw)
  assert.equal(data.name, 'antt')
  assert.ok(body.length > 1000)
})

test('parseFrontmatter 容忍没有 frontmatter 的文本', () => {
  const { data, body } = parseFrontmatter('hello')
  assert.deepEqual(data, {})
  assert.equal(body, 'hello')
})

test('findRepoRoot 找到仓库根', () => {
  const found = findRepoRoot(pluginDir)
  assert.equal(found, repoRoot)
})

test('findRepoRoot 在父目录里找到唯一仓库', () => {
  assert.equal(findRepoRoot(dirname(repoRoot)), repoRoot)
})

test('findRepoRoot 在没有仓库时返回 undefined', () => {
  assert.equal(findRepoRoot('/definitely/not/a/rattle/repo'), undefined)
})

test('sanitizePatch 只保留已知字段并夹紧范围', () => {
  const next = sanitizePatch({
    repoRoot: '  /tmp/x  ',
    bazelPath: '   ',
    language: 'zh',
    allowUnproved: true,
    defaultTimeoutMs: 5,
    maxTimeoutMs: 1e12,
    unknown: 'drop me',
  })
  assert.deepEqual(next, {
    repoRoot: '/tmp/x',
    bazelPath: 'bazel',
    language: 'zh',
    allowUnproved: true,
    defaultTimeoutMs: 1000,
    maxTimeoutMs: 1800000,
  })
})

test('sanitizePatch 忽略非对象', () => {
  assert.deepEqual(sanitizePatch(null), {})
  assert.deepEqual(sanitizePatch('x'), {})
})

test('clip 截断超长输出', () => {
  const long = 'a'.repeat(10)
  assert.equal(clip(long, 5), 'aaaaa\n… [输出已截断，共 10 字符]')
  assert.equal(clip('abc', 5), 'abc')
})

test('probeExecutable 对绝对路径也取版本', () => {
  const probe = probeExecutable(process.execPath, ['--version'])
  assert.equal(probe.ok, true)
  assert.ok(probe.version.startsWith('v'), `版本首行异常：${probe.version}`)
})

test('probeExecutable 报告不存在的命令', () => {
  const probe = probeExecutable('definitely-not-a-command-xyz', ['--version'])
  assert.equal(probe.ok, false)
  assert.ok(probe.error !== undefined)
})

test('renderResult 输出退出码与流', () => {
  const text = renderResult('bazel build //x', { code: 0, timedOut: false, stdout: 'hi', stderr: '' })
  assert.match(text, /\$ bazel build \/\/x/)
  assert.match(text, /退出码：0/)
  assert.match(text, /hi/)
})

test('renderResult 标记超时', () => {
  const text = renderResult('x', { code: null, timedOut: true, stdout: '', stderr: '' })
  assert.match(text, /退出码：超时/)
})

test('runCommand 捕获 stdout 与退出码', async () => {
  const result = await runCommand({ command: process.execPath, args: ['-e', 'console.log("ok")'], cwd: pluginDir, timeoutMs: 10000 })
  assert.equal(result.ok, true)
  assert.equal(result.code, 0)
  assert.match(result.stdout, /ok/)
})

test('runCommand 报告非零退出码', async () => {
  const result = await runCommand({ command: process.execPath, args: ['-e', 'process.exit(3)'], cwd: pluginDir, timeoutMs: 10000 })
  assert.equal(result.ok, false)
  assert.equal(result.code, 3)
})

test('runCommand 在超时时杀掉进程', async () => {
  const result = await runCommand({ command: process.execPath, args: ['-e', 'setTimeout(()=>{},60000)'], cwd: pluginDir, timeoutMs: 300 })
  assert.equal(result.timedOut, true)
  assert.equal(result.ok, false)
})

test('runCommand 响应取消信号', async () => {
  const controller = new AbortController()
  const pending = runCommand({ command: process.execPath, args: ['-e', 'setTimeout(()=>{},60000)'], cwd: pluginDir, timeoutMs: 60000, signal: controller.signal })
  setTimeout(() => controller.abort(), 100)
  const result = await pending
  assert.equal(result.ok, false)
  assert.equal(result.error, 'aborted')
})

console.log(`\n${passed} passed`)
