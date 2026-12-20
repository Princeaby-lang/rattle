# @xiaohuangbo/dsh-rattle · Rattle 插件

[![powered by dsh](https://img.shields.io/badge/powered_by-dsh-4D6BFE?style=flat-square&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai/deepseek-harness)

> English: [README.md](README.md)

把 [Rattle](../../README.zh.md) 验证语言与 AnTT 证明助手接进 DeepSeek Harness：注册两个 Agent 技能、提供一个驱动工具链的模型工具、并给出中文优先的设置页与工具链状态卡。

## 这是什么

Rattle 是一门类 Rust 的依赖类型语言，契约与证明用 AnTT 书写；它的编译器自举、后端经过验证。这个插件让 DSH 里的 agent 直接用上这套工具链：

- **技能**：注册仓库自带的 `rattle` 与 `antt` 两个 Agent Skill（含 `references/` 参考文档），agent 遇到 `.rt` / `.antt` 文件时能按技能里的方法写契约、补证明、改错误。
- **工具**：注册模型工具 `rattle`，用五个动作驱动 Bazel / AnTT / Rattle 编译器，带超时、取消与输出上限。
- **网页设置**：设置页里多一页「Rattle」，配置仓库根与工具链路径，改动即时生效。
- **工具链状态**：设置页顶部显示 bazel / antt / rattle 是否就绪，带路径、版本与一键刷新，不占用输入栏。

插件**不内置** Rattle 语言与证明助手；它指向你本地的仓库检出。

## 安装

### 从 npm（推荐）

```bash
dsh plugin add @xiaohuangbo/dsh-rattle
```

固定版本：

```bash
dsh plugin add @xiaohuangbo/dsh-rattle@0.1.0
```

### 从本仓库离线安装（中国大陆 / 内网）

不依赖外网 registry，直接打包成 tgz 安装：

```bash
cd dsh-plugin
npm run pack:offline          # 生成 dist/xiaohuangbo-dsh-rattle-<版本>.tgz 与 sha256
dsh plugin add ./dist/xiaohuangbo-dsh-rattle-0.1.0.tgz
```

把 tgz 拷到目标机器后同样用 `dsh plugin add <tgz>` 安装。没有 `dsh` 命令时，在网页 **Plugins → Add plugin** 里选本地目录或 tgz。

### 内网私有 registry

```bash
# 1) 目标机器上把 scope 指向你的私有 registry（Verdaccio / Nexus / 腾讯云杉等）
npm config set @xiaohuangbo:registry https://npm.example.internal

# 2) 安装
dsh plugin add @xiaohuangbo/dsh-rattle
```

`scripts/setup-mirror.sh` 会顺手把 npm 默认 registry 换成 npmmirror（淘宝镜像），加快依赖下载：

```bash
bash scripts/setup-mirror.sh          # 设置 registry=https://registry.npmmirror.com
bash scripts/setup-mirror.sh --reset  # 恢复官方 registry
```

### 作为 DSH 插件市场索引

`market/index.json` 是符合 DSH 插件市场索引格式的清单。把它托管到任意 HTTPS 地址（GitHub Pages、Gitee Pages、内网静态服务器），然后在 DSH **Plugins → Discover** 里添加该索引 URL，即可搜索并一键安装。

```bash
node scripts/gen-market-index.mjs      # 按当前 package.json 重新生成 market/index.json
```

## 配置

设置页 **Settings → Rattle**，或直接改 `cordis.patch.yml` 里 `dsh-rattle` 行的 `config`：

| 字段 | 默认 | 含义 |
|---|---|---|
| `repoRoot` | `''` | Rattle 仓库根（同时含 `rattle/` 与 `antt/`）。留空则从会话工作目录向上自动查找。 |
| `bazelPath` | `bazel` | bazel 可执行文件；可写绝对路径。 |
| `anttPath` | `''` | antt 可执行文件。留空则依次尝试 `antt/target/release/antt` 与 PATH 中的 `antt`。 |
| `rattlePath` | `''` | rattle 可执行文件。留空则用 `rattle/build/rattle`。 |
| `defaultTimeoutMs` | `120000` | 工具默认超时。 |
| `maxTimeoutMs` | `1800000` | 工具允许的最大超时。 |
| `allowUnproved` | `false` | 允许 `build` 动作追加 `--unproved`（最快，但不提供任何保证）。 |
| `language` | `auto` | 界面语言：`auto` / `zh` / `en`。 |

所有字段都是 volatile：改完立即生效，无需重启 DSH。

## 工具 `rattle`

| 动作 | 等价命令 | 说明 |
|---|---|---|
| `status` | — | 探测 bazel / antt / rattle 是否就绪，返回路径与提示。 |
| `dev` | `bazel run <target> [-- --only PREFIX]` | 证明 / dev 循环；`only` 只跑名字以该前缀开头的函数。 |
| `build` | `bazel build <target>` | 构建；`allowUnproved` 打开时追加 `--unproved`。 |
| `test` | `bazel test <target>` | 运行测试。 |
| `antt-check` | `antt check <file>` | 检查一个 `.antt` 文件。 |

参数：`action`（必填）、`target`、`only`、`workdir`、`timeout_ms`、`extra_args`。

典型用法（对应 `skills/rattle` 里的证明循环）：

```
rattle(action="dev", target="//tests/programs/cat.dev")
rattle(action="dev", target="//tests/programs/cat.dev", only="find")
rattle(action="antt-check", target="src/Foo.antt")
```

## 技能

- `rattle` — 写 Rattle 代码、契约与证明；含 `references/{errors,large,lemmas}.md`。
- `antt` — 写 AnTT 定义与证明；含语法、策略与错误对照表。

技能注册为 `bundled` 来源，随包分发，无需联网。

## 目录结构

```
dsh-plugin/
├── index.js            # Host：技能注册、rattle 工具、Remote 方法、Config
├── client.js           # Client：语言包、Remote 挂载、设置页（含工具链状态卡）
├── lib/
│   ├── core.js         # 纯逻辑：frontmatter、路径、命令执行、配置校验
│   └── tool.js         # 工具定义与命令规划
├── locale/             # en.json / zh.json（含 meta.title/description/detail）
├── docs/               # DETAIL.md / DETAIL.zh.md / preview.svg
├── skills/             # rattle/ 与 antt/ 技能（随包分发）
├── market/index.json   # DSH 插件市场索引样例
├── scripts/            # 离线打包、镜像设置、市场索引生成
└── test/               # 45 个测试，不依赖 DSH 运行时
```

## 开发与测试

```bash
npm test          # 45 个测试：核心逻辑、命令规划、Client 契约、清单与显示资源
node --check index.js && node --check client.js
```

测试不启动浏览器、不连接 DSH，只检查纯逻辑与静态契约；安装后的渲染效果需在网页里确认。

## 发布

必须在 `dsh-plugin/` 目录下发布（`package.json` 在这里，不在仓库根）：

```bash
cd dsh-plugin

# 1) 发布前检查：登录状态、版本冲突、包内容
npm run publish:check              # 默认检查 npmjs
bash scripts/publish-check.sh gh   # 检查 GitHub Packages

# 2) 发布
npm run publish:npm                # npmjs
npm run publish:gh                 # GitHub Packages
```

`prepublishOnly` 会在发布前自动跑一遍 `npm test`。

### 两个 registry 的区别

`~/.npmrc` 里通常有一行 `@xiaohuangbo:registry=https://npm.pkg.github.com/`。**它优先级高于 `--registry`**，所以只写 `--registry=https://registry.npmjs.org` 仍会发到 GitHub Packages。`publish:npm` 因此显式覆盖了作用域：

```bash
npm publish --@xiaohuangbo:registry=https://registry.npmjs.org \
            --registry=https://registry.npmjs.org --access public
```

验证到底发到了哪里，直接问 registry 本身，不要用 `npm view`（它也会被作用域配置带偏）：

```bash
curl -s -o /dev/null -w '%{http_code}\n' https://registry.npmjs.org/@xiaohuangbo%2fdsh-rattle
```

### 常见坑

- **在仓库根运行** `npm publish` 会报 `ENOENT ... /rattle_for_deepseek_harness/package.json`——`cd dsh-plugin` 再发。
- **npmjs 要求一次性验证码（EOTP）**：报错 `EOTP`，浏览器完成认证，或加 `--otp <验证码>`。GitHub Packages 不需要。
- **`npm whoami` 返回 401**：token 失效，先 `npm login --registry=https://registry.npmjs.org`。
- **版本已存在**：npm 不允许覆盖，先改 `package.json` 的 `version`，再 `node scripts/gen-market-index.mjs` 同步市场索引。

## 兼容性

- DeepSeek Harness `^0.3.0-rc.2`
- Linux / macOS（Rattle 工具链本身只支持 x86-64 Linux）
- 需要 `bazel`（Bazelisk）与可选的 `antt`、`build/rattle`

## 许可证

Apache-2.0。Rattle 与 AnTT 上游版权归 Anthropic PBC，见仓库根 [LICENSE](../LICENSE) 与各子项目 NOTICE。
