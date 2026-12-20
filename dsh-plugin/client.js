/**
 * @xiaohuangbo/dsh-rattle — DeepSeek Harness 的 Rattle 插件（Client 半部分）
 *
 * 三件事：
 *   1. 注册中英文语言包；
 *   2. 把 Host 的 getConfig / update / status 挂成 Remote 命名空间；
 *   3. 在设置页加一页「Rattle」，并在输入框上方加一个工具链状态胶囊。
 *
 * 每一步都用 guard 包住：任何一步失败只降级该步，绝不让整个插件条目激活失败。
 */
window.__ModuleLoader__.load({
  id: '@xiaohuangbo/dsh-rattle',
  factory(require) {
    const React = require('react')
    const h = React.createElement
    const { useState, useEffect, useCallback, useRef } = React

    const NS = 'dsh-rattle'
    const ENTRY = NS
    const PACKAGE = '@xiaohuangbo/dsh-rattle'

    /* ------------------------------ 语言包 ------------------------------ */

    const zh = {
      'settings.nav': 'Rattle',
      'settings.title': 'Rattle 工具链',
      'settings.intro': '配置 Rattle 仓库与工具链路径。改动即时生效，无需重启 DSH。',
      'settings.repoRoot': '仓库根目录',
      'settings.repoRoot.desc': '同时含 rattle/ 与 antt/ 的那一层。留空则从会话工作目录向上自动查找。',
      'settings.bazelPath': 'bazel 路径',
      'settings.bazelPath.desc': '默认 bazel（从 PATH 查找），也可写绝对路径。',
      'settings.anttPath': 'antt 路径',
      'settings.anttPath.desc': '留空则依次尝试 antt/target/release/antt 与 PATH 中的 antt。',
      'settings.rattlePath': 'rattle 路径',
      'settings.rattlePath.desc': '留空则使用 rattle/build/rattle（需先完成自举）。',
      'settings.defaultTimeoutMs': '默认超时（毫秒）',
      'settings.maxTimeoutMs': '最大超时（毫秒）',
      'settings.allowUnproved': '允许 --unproved',
      'settings.allowUnproved.desc': '开启后 build 动作会追加 --unproved：最快，但不提供任何保证。',
      'settings.language': '界面语言',
      'settings.language.auto': '自动',
      'settings.language.zh': '简体中文',
      'settings.language.en': 'English',
      'settings.save': '保存',
      'settings.saving': '保存中…',
      'settings.saved': '已保存，即时生效',
      'settings.saveFailed': '保存失败：{error}',
      'settings.probe': '检测工具链',
      'settings.probing': '检测中…',
      'settings.probeFailed': '检测失败：{error}',
      'settings.status': '工具链状态',
      'settings.status.ready': '工具链已就绪',
      'settings.status.notReady': '工具链未就绪',
      'settings.refresh': '刷新',
      'settings.loadFailed': '读取配置失败，请刷新页面重试',
      'settings.remoteMissing': 'Host 未就绪：设置页暂时无法读写配置。',
    }

    const en = {
      'settings.nav': 'Rattle',
      'settings.title': 'Rattle toolchain',
      'settings.intro': 'Configure the Rattle repository and toolchain paths. Changes apply immediately; no restart needed.',
      'settings.repoRoot': 'Repository root',
      'settings.repoRoot.desc': 'The directory that contains both rattle/ and antt/. Leave empty to search upward from the session directory.',
      'settings.bazelPath': 'bazel path',
      'settings.bazelPath.desc': 'Defaults to bazel from PATH; an absolute path also works.',
      'settings.anttPath': 'antt path',
      'settings.anttPath.desc': 'Leave empty to try antt/target/release/antt, then antt on PATH.',
      'settings.rattlePath': 'rattle path',
      'settings.rattlePath.desc': 'Leave empty to use rattle/build/rattle (requires a completed bootstrap).',
      'settings.defaultTimeoutMs': 'Default timeout (ms)',
      'settings.maxTimeoutMs': 'Maximum timeout (ms)',
      'settings.allowUnproved': 'Allow --unproved',
      'settings.allowUnproved.desc': 'When on, the build action appends --unproved: fastest, but no guarantees at all.',
      'settings.language': 'Interface language',
      'settings.language.auto': 'Auto',
      'settings.language.zh': '简体中文',
      'settings.language.en': 'English',
      'settings.save': 'Save',
      'settings.saving': 'Saving…',
      'settings.saved': 'Saved; applies immediately',
      'settings.saveFailed': 'Save failed: {error}',
      'settings.probe': 'Check toolchain',
      'settings.probing': 'Checking…',
      'settings.probeFailed': 'Check failed: {error}',
      'settings.status': 'Toolchain status',
      'settings.status.ready': 'Toolchain ready',
      'settings.status.notReady': 'Toolchain not ready',
      'settings.refresh': 'Refresh',
      'settings.loadFailed': 'Could not read configuration. Reload the page and try again.',
      'settings.remoteMissing': 'Host not ready: configuration cannot be read or written yet.',
    }

    /* ------------------------------ 小工具 ------------------------------ */

    /** 极简 i18n：auto 跟随 DSH，否则用设置值。 */
    const i18n = {
      forced: undefined,
      dsh: 'en',
      setDshActive(active) { this.dsh = String(active ?? 'en') },
      setForced(value) { this.forced = value === 'zh' || value === 'en' ? value : undefined },
      locale() { return this.forced ?? (this.dsh.toLowerCase().startsWith('zh') ? 'zh' : 'en') },
      t(key, params) {
        const dict = this.locale() === 'zh' ? zh : en
        let text = dict[key] ?? en[key] ?? key
        if (params !== undefined) {
          for (const [name, value] of Object.entries(params)) text = text.replaceAll(`{${name}}`, String(value))
        }
        return text
      },
    }

    /** 每一步独立保护：任何一步失败只降级该步。 */
    function guard(label, fn) {
      try {
        return fn()
      } catch (error) {
        console.error(`[${PACKAGE}] ${label} failed:`, error)
        return undefined
      }
    }

    async function guardAsync(label, fn) {
      try {
        return await fn()
      } catch (error) {
        console.error(`[${PACKAGE}] ${label} failed:`, error)
        return undefined
      }
    }

    const inputStyle = {
      width: '100%',
      boxSizing: 'border-box',
      padding: '6px 8px',
      borderRadius: 6,
      border: '1px solid var(--dsw-alias-border, #d0d0d0)',
      background: 'var(--dsw-alias-bg, transparent)',
      color: 'inherit',
      font: 'inherit',
    }
    const labelStyle = { display: 'block', fontWeight: 600, marginBottom: 4 }
    const descStyle = { display: 'block', opacity: 0.7, fontSize: 12, marginTop: 2, marginBottom: 10 }
    const buttonStyle = {
      padding: '6px 12px',
      borderRadius: 6,
      border: '1px solid var(--dsw-alias-border, #d0d0d0)',
      background: 'var(--dsw-alias-bg, transparent)',
      color: 'inherit',
      font: 'inherit',
      cursor: 'pointer',
    }

    /* ------------------------------ 设置页 ------------------------------ */

    const FIELDS = [
      { key: 'repoRoot', type: 'text' },
      { key: 'bazelPath', type: 'text' },
      { key: 'anttPath', type: 'text' },
      { key: 'rattlePath', type: 'text' },
      { key: 'defaultTimeoutMs', type: 'number' },
      { key: 'maxTimeoutMs', type: 'number' },
    ]

    function RattleSettings(props) {
      const api = props.rattle
      const [form, setForm] = useState(null)
      const [status, setStatus] = useState(null)
      const [message, setMessage] = useState(null)
      const [busy, setBusy] = useState(false)

      const load = useCallback(() => {
        if (api === undefined) { setMessage({ kind: 'error', text: i18n.t('settings.remoteMissing') }); return }
        Promise.resolve(api.config())
          .then((result) => {
            if (result !== null && typeof result === 'object' && result.ok === true) setForm(result.value)
            else setMessage({ kind: 'error', text: i18n.t('settings.loadFailed') })
          })
          .catch(() => setMessage({ kind: 'error', text: i18n.t('settings.loadFailed') }))
      }, [api])

      useEffect(() => { load() }, [load])

      const probe = useCallback(() => {
        if (api === undefined) return
        setBusy(true)
        Promise.resolve(api.status())
          .then((result) => {
            if (result !== null && typeof result === 'object' && result.ok === true) setStatus(result.value)
            else setMessage({ kind: 'error', text: i18n.t('settings.probeFailed', { error: result?.error ?? 'unknown' }) })
          })
          .catch((error) => setMessage({ kind: 'error', text: i18n.t('settings.probeFailed', { error: String(error) }) }))
          .finally(() => setBusy(false))
      }, [api])

      useEffect(() => { probe() }, [probe])

      const save = useCallback(() => {
        if (api === undefined || form === null) return
        setBusy(true)
        Promise.resolve(api.update(form))
          .then((result) => {
            if (result !== null && typeof result === 'object' && result.ok === true) {
              setForm(result.value)
              setMessage({ kind: 'ok', text: i18n.t('settings.saved') })
            } else {
              setMessage({ kind: 'error', text: i18n.t('settings.saveFailed', { error: result?.error ?? 'unknown' }) })
            }
          })
          .catch((error) => setMessage({ kind: 'error', text: i18n.t('settings.saveFailed', { error: String(error) }) }))
          .finally(() => setBusy(false))
      }, [api, form])

      const set = (key, value) => setForm((current) => ({ ...(current ?? {}), [key]: value }))

      const notes = status?.notes ?? []
      const reportLines = status === null ? [] : [
        `仓库根：${status.repoRoot ?? ''}`,
        `${status.bazel?.ok ? '✅' : '❌'} bazel：${status.bazel?.path ?? ''}${status.bazel?.version ? `（${status.bazel.version}）` : ''}`,
        `${status.antt?.ok ? '✅' : '❌'} antt：${status.antt?.path ?? ''}${status.antt?.version ? `（${status.antt.version}）` : ''}`,
        `${status.rattle?.ok ? '✅' : '❌'} rattle：${status.rattle?.path ?? ''}${status.rattle?.ok ? '' : '（尚未构建）'}`,
        ...(notes.length > 0 ? ['', '提示：', ...notes.map((note) => `- ${note}`)] : []),
      ]

      const ready = status?.ready === true
      const statusCard = h('div', {
        style: {
          marginBottom: 16,
          padding: 12,
          borderRadius: 8,
          border: '1px solid var(--dsw-alias-border, #d0d0d0)',
          background: 'var(--dsw-alias-bg-subtle, rgba(127,127,127,0.10))',
        },
      },
        h('div', { style: { display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, marginBottom: 8 } },
          h('span', { style: { fontWeight: 600 } }, i18n.t('settings.status')),
          h('button', { style: buttonStyle, disabled: busy, onClick: probe }, busy ? i18n.t('settings.probing') : i18n.t('settings.refresh')),
        ),
        h('div', {
          style: { marginBottom: 6, color: ready ? 'var(--dsw-alias-success, #2e7d32)' : 'var(--dsw-alias-danger, #c0392b)' },
        }, status === null ? i18n.t('settings.probing') : (ready ? i18n.t('settings.status.ready') : i18n.t('settings.status.notReady'))),
        h('pre', {
          style: {
            margin: 0,
            whiteSpace: 'pre-wrap',
            wordBreak: 'break-word',
            fontSize: 12,
            maxHeight: 240,
            overflow: 'auto',
          },
        }, reportLines.join('\n')),
      )

      return h('div', { style: { maxWidth: 720, padding: '8px 0' } },
        h('h2', { style: { margin: '0 0 4px', fontSize: 18 } }, i18n.t('settings.title')),
        h('p', { style: { margin: '0 0 16px', opacity: 0.75 } }, i18n.t('settings.intro')),

        statusCard,

        FIELDS.map((field) => h('div', { key: field.key },
          h('label', { style: labelStyle }, i18n.t(`settings.${field.key}`)),
          h('input', {
            type: field.type,
            style: inputStyle,
            value: form?.[field.key] ?? '',
            onChange: (event) => set(field.key, field.type === 'number' ? Number(event.target.value) : event.target.value),
          }),
          h('span', { style: descStyle }, i18n.t(`settings.${field.key}.desc`)),
        )),

        h('div', { style: { marginBottom: 12 } },
          h('label', { style: { ...labelStyle, display: 'flex', alignItems: 'center', gap: 8 } },
            h('input', {
              type: 'checkbox',
              checked: form?.allowUnproved === true,
              onChange: (event) => set('allowUnproved', event.target.checked),
            }),
            i18n.t('settings.allowUnproved'),
          ),
          h('span', { style: descStyle }, i18n.t('settings.allowUnproved.desc')),
        ),

        h('div', { style: { marginBottom: 16 } },
          h('label', { style: labelStyle }, i18n.t('settings.language')),
          h('select', {
            style: inputStyle,
            value: form?.language ?? 'auto',
            onChange: (event) => set('language', event.target.value),
          },
            h('option', { value: 'auto' }, i18n.t('settings.language.auto')),
            h('option', { value: 'zh' }, i18n.t('settings.language.zh')),
            h('option', { value: 'en' }, i18n.t('settings.language.en')),
          ),
        ),

        h('div', { style: { display: 'flex', gap: 8, marginBottom: 12 } },
          h('button', { style: buttonStyle, disabled: busy, onClick: save }, busy ? i18n.t('settings.saving') : i18n.t('settings.save')),
        ),

        message === null ? null : h('div', {
          style: { marginBottom: 12, color: message.kind === 'error' ? 'var(--dsw-alias-danger, #c0392b)' : 'var(--dsw-alias-success, #2e7d32)' },
        }, message.text),
      )
    }

    /* ------------------------------ 插件入口 ------------------------------ */

    const inject = ['remote', 'slots', 'locale']

    async function apply(ctx) {
      // 1) 语言包
      guard('locale dictionaries', () => ctx.effect(() => ctx.locale.register(NS, { zh, en }), `${PACKAGE}: locale`))

      // 2) 挂载 Remote 命名空间（Host 的 getConfig / update / status）
      await guardAsync('remote namespace mount', async () => {
        const zodModule = require('zod')
        const z = zodModule.z ?? zodModule
        const mkCodec = (typeSymbol, schema, jsonSchema) => ({
          mode: 'strict',
          typeSymbol,
          create: () => schema,
          ...(jsonSchema === undefined ? {} : { jsonSchema }),
        })
        const codecString = (typeSymbol) => mkCodec(typeSymbol, z.string(), { type: 'string' })
        const codecAnyResult = (typeSymbol) => mkCodec(typeSymbol, z.any(), { type: 'object' })
        const contribution = {
          package: PACKAGE,
          descriptors: [
            {
              id: `${ENTRY}#getConfig`,
              service: NS,
              namespace: NS,
              method: 'getConfig',
              invocation: { kind: 'direct' },
              parameters: [],
              result: codecAnyResult(`${ENTRY}#getConfig:result`),
            },
            {
              id: `${ENTRY}#update`,
              service: NS,
              namespace: NS,
              method: 'update',
              invocation: { kind: 'direct' },
              parameters: [
                { name: 'patch', wire: 'patch', source: 'json', codec: codecAnyResult(`${ENTRY}#update:patch`) },
              ],
              result: codecAnyResult(`${ENTRY}#update:result`),
            },
            {
              id: `${ENTRY}#status`,
              service: NS,
              namespace: NS,
              method: 'status',
              invocation: { kind: 'direct' },
              parameters: [],
              result: codecAnyResult(`${ENTRY}#status:result`),
            },
          ],
        }
        const disposeMount = await ctx.remote.$mount(contribution)
        ctx.effect(() => () => { Promise.resolve(disposeMount()).catch(() => {}) }, `${PACKAGE}: remote mount`)
      })

      // 3) 界面语言：auto 跟随 DSH；设置页改了 language 后由 Host 配置决定
      guard('language sync', () => ctx.effect(() => {
        const locale = ctx.locale
        const readDsh = () => {
          try {
            const snapshot = typeof locale?.getLocale === 'function' ? locale.getLocale() : undefined
            if (snapshot !== undefined && snapshot !== null) i18n.setDshActive(snapshot.active)
          } catch { /* 语言服务不可用时保持现状 */ }
        }
        readDsh()
        const off = typeof locale?.subscribe === 'function' ? locale.subscribe(() => readDsh()) : undefined
        const bridge = ctx.get(`remote.${NS}`)
        if (bridge !== undefined) {
          Promise.resolve()
            .then(() => bridge.getConfig())
            .then((result) => {
              if (result !== null && typeof result === 'object' && result.ok === true) i18n.setForced(result.value?.language)
            })
            .catch(() => {})
        }
        return () => { if (typeof off === 'function') off() }
      }, `${PACKAGE}: language sync`))

      // 4) 设置页里的「Rattle」一页
      guard('settings section', () => {
        const api = () => ctx.get(`remote.${NS}`)
        return ctx.slots.inject('settings.section', () => ctx.slots.register({
          name: 'settings.section',
          id: 'rattle',
          order: 30,
          label: () => i18n.t('settings.nav'),
          locale: NS,
          inject: () => ({
            rattle: {
              config: () => api()?.getConfig(),
              update: (patch) => api()?.update(patch),
              status: () => api()?.status(),
            },
          }),
        }, RattleSettings))
      })

    }

    return { inject, apply }
  },
})
