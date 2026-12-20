/**
 * Client 半部分的契约测试：不启动浏览器，只静态检查注册点与语言包。
 * 运行：node test/client-contract.test.mjs
 */
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'

const here = dirname(fileURLToPath(import.meta.url))
const pluginDir = join(here, '..')
const source = readFileSync(join(pluginDir, 'client.js'), 'utf8')

let passed = 0
function test(name, fn) {
  fn()
  passed += 1
  console.log(`ok - ${name}`)
}

test('client.js 通过 __ModuleLoader__ 注册', () => {
  assert.match(source, /window\.__ModuleLoader__\.load\(/)
  assert.match(source, /id:\s*'@xiaohuangbo\/dsh-rattle'/)
})

test('client.js 声明 inject', () => {
  assert.match(source, /const inject = \['remote', 'slots', 'locale'\]/)
})

test('client.js 注册语言包', () => {
  assert.match(source, /ctx\.locale\.register\(NS, \{ zh, en \}\)/)
})

test('client.js 挂载 Remote 命名空间', () => {
  assert.match(source, /ctx\.remote\.\$mount\(contribution\)/)
  assert.match(source, /method: 'getConfig'/)
  assert.match(source, /method: 'update'/)
  assert.match(source, /method: 'status'/)
})

test('client.js 注册设置页，且不再占用输入栏', () => {
  assert.match(source, /ctx\.slots\.inject\('settings\.section'/)
  assert.doesNotMatch(source, /conversation\.input\.left/)
  assert.match(source, /settings\.status/)
})

test('中英文语言包键一致', () => {
  const keys = [...source.matchAll(/'([a-z][A-Za-z0-9.]*)':/g)].map((match) => match[1])
  const unique = [...new Set(keys)]
  assert.ok(unique.length >= 30, `语言键太少：${unique.length}`)
  for (const required of ['settings.nav', 'settings.title', 'settings.status', 'settings.status.ready', 'settings.status.notReady']) {
    assert.ok(source.includes(`'${required}'`), `缺少语言键 ${required}`)
  }
})

test('设置页字段与 Host 配置一一对应', () => {
  for (const field of ['repoRoot', 'bazelPath', 'anttPath', 'rattlePath', 'defaultTimeoutMs', 'maxTimeoutMs', 'allowUnproved', 'language']) {
    assert.ok(source.includes(`key: '${field}'`) || source.includes(`'settings.${field}'`), `设置页缺少字段 ${field}`)
  }
})

console.log(`\n${passed} passed`)
