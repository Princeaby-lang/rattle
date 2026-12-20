# @xiaohuangbo/dsh-rattle

[![powered by dsh](https://img.shields.io/badge/powered_by-dsh-4D6BFE?style=flat-square&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai/deepseek-harness)

> 简体中文：[README.zh.md](README.zh.md)

A DeepSeek Harness plugin for [Rattle](../../README.md): it registers the two agent skills, adds a model tool that drives the toolchain, and contributes a settings page with a live toolchain status card.

## What this is

Rattle is a Rust-like dependently-typed language whose contracts and proofs are written in AnTT; its compiler is self-hosted and its backend is verified. This plugin puts that toolchain in reach of an agent in DSH:

- **Skills** — registers the repository's `rattle` and `antt` Agent Skills, including the `references/` documents, so an agent touching `.rt` or `.antt` files writes contracts, closes goals and reads errors the documented way.
- **Tool** — registers the model tool `rattle`, which drives Bazel, AnTT and the Rattle compiler through five actions with timeouts, cancellation and bounded output.
- **Web settings** — adds a **Rattle** page to Settings for the repository root and toolchain paths; changes apply immediately.
- **Toolchain status** — the settings page shows whether bazel, antt and rattle are ready, with paths, versions and a refresh button; it does not occupy the composer.

The plugin does **not** bundle the Rattle language or the proof assistant; it points at a local checkout.

## Installation

### From npm (recommended)

```bash
dsh plugin add @xiaohuangbo/dsh-rattle
```

Pin a version:

```bash
dsh plugin add @xiaohuangbo/dsh-rattle@0.1.0
```

### Offline, from this repository

No external registry is needed; pack a tgz and install it:

```bash
cd dsh-plugin
npm run pack:offline          # writes dist/xiaohuangbo-dsh-rattle-<version>.tgz and its sha256
dsh plugin add ./dist/xiaohuangbo-dsh-rattle-0.1.0.tgz
```

Copy the tgz to the target machine and install it the same way. Without the `dsh` command, use **Plugins → Add plugin** and pick a local directory or tgz.

### Private registry (intranet)

```bash
npm config set @xiaohuangbo:registry https://npm.example.internal
dsh plugin add @xiaohuangbo/dsh-rattle
```

`scripts/setup-mirror.sh` points the default npm registry at npmmirror for faster dependency downloads in mainland China:

```bash
bash scripts/setup-mirror.sh          # registry=https://registry.npmmirror.com
bash scripts/setup-mirror.sh --reset  # back to the official registry
```

### As a DSH plugin market index

`market/index.json` follows the DSH plugin market index format. Host it at any HTTPS address (GitHub Pages, Gitee Pages, an intranet static server), then add that URL under **Plugins → Discover** to search and install in one click.

```bash
node scripts/gen-market-index.mjs      # regenerate market/index.json from package.json
```

## Configuration

Under **Settings → Rattle**, or by editing the `config` of the `dsh-rattle` row in `cordis.patch.yml`:

| Field | Default | Meaning |
|---|---|---|
| `repoRoot` | `''` | Rattle repository root (contains both `rattle/` and `antt/`). Empty searches upward from the session directory. |
| `bazelPath` | `bazel` | The bazel executable; an absolute path also works. |
| `anttPath` | `''` | The antt executable. Empty tries `antt/target/release/antt`, then `antt` on PATH. |
| `rattlePath` | `''` | The rattle executable. Empty uses `rattle/build/rattle`. |
| `defaultTimeoutMs` | `120000` | Default tool timeout. |
| `maxTimeoutMs` | `1800000` | Maximum tool timeout. |
| `allowUnproved` | `false` | Let the `build` action append `--unproved` (fastest, no guarantees). |
| `language` | `auto` | Interface language: `auto` / `zh` / `en`. |

Every field is volatile: changes apply immediately without restarting DSH.

## The `rattle` tool

| Action | Equivalent command | Notes |
|---|---|---|
| `status` | — | Probes bazel / antt / rattle and reports paths and hints. |
| `dev` | `bazel run <target> [-- --only PREFIX]` | Proof / dev loop; `only` runs just functions with that name prefix. |
| `build` | `bazel build <target>` | Build; appends `--unproved` when `allowUnproved` is on. |
| `test` | `bazel test <target>` | Run tests. |
| `antt-check` | `antt check <file>` | Check one `.antt` file. |

Parameters: `action` (required), `target`, `only`, `workdir`, `timeout_ms`, `extra_args`.

Typical use, matching the proof loop in `skills/rattle`:

```
rattle(action="dev", target="//tests/programs/cat.dev")
rattle(action="dev", target="//tests/programs/cat.dev", only="find")
rattle(action="antt-check", target="src/Foo.antt")
```

## Skills

- `rattle` — write Rattle code, contracts and proofs; ships `references/{errors,large,lemmas}.md`.
- `antt` — write AnTT definitions and proofs; ships the syntax, tactic and error tables.

Both are registered with the `bundled` source and ship with the package, so no network is needed.

## Layout

```
dsh-plugin/
├── index.js            # Host: skills, the rattle tool, Remote methods, Config
├── client.js           # Client: locale, Remote mount, settings page (with toolchain status card)
├── lib/
│   ├── core.js         # Pure logic: frontmatter, paths, command execution, config checks
│   └── tool.js         # Tool definition and command planning
├── locale/             # en.json / zh.json (meta.title/description/detail)
├── docs/               # DETAIL.md / DETAIL.zh.md / preview.svg
├── skills/             # the rattle/ and antt/ skills, shipped with the package
├── market/index.json   # sample DSH plugin market index
├── scripts/            # offline packaging, mirror setup, market index generation
└── test/               # 45 tests, no DSH runtime required
```

## Development and tests

```bash
npm test          # 45 tests: core logic, command planning, Client contract, manifest and display resources
node --check index.js && node --check client.js
```

The tests start no browser and connect to no DSH; they check pure logic and static contracts. Rendered results after installation must be confirmed in the web page.

## Publishing

Publish from `dsh-plugin/` (the `package.json` lives there, not at the repository root):

```bash
cd dsh-plugin

# 1) Preflight: login, version collision, package contents
npm run publish:check              # npmjs by default
bash scripts/publish-check.sh gh   # GitHub Packages

# 2) Publish
npm run publish:npm                # npmjs
npm run publish:gh                 # GitHub Packages
```

`prepublishOnly` runs `npm test` before publishing.

### The two registries

`~/.npmrc` usually holds `@xiaohuangbo:registry=https://npm.pkg.github.com/`. **It outranks `--registry`**, so passing only `--registry=https://registry.npmjs.org` still publishes to GitHub Packages. `publish:npm` therefore overrides the scope explicitly:

```bash
npm publish --@xiaohuangbo:registry=https://registry.npmjs.org \
            --registry=https://registry.npmjs.org --access public
```

To verify where a version landed, ask the registry itself rather than `npm view` (which the scope config also redirects):

```bash
curl -s -o /dev/null -w '%{http_code}\n' https://registry.npmjs.org/@xiaohuangbo%2fdsh-rattle
```

### Common traps

- **Running at the repository root** fails with `ENOENT ... /rattle_for_deepseek_harness/package.json`; `cd dsh-plugin` first.
- **npmjs asks for a one-time password (EOTP)**: complete the browser authentication, or pass `--otp <code>`. GitHub Packages does not.
- **`npm whoami` returns 401**: the token expired; run `npm login --registry=https://registry.npmjs.org`.
- **Version already exists**: npm refuses to overwrite; bump `version` in `package.json`, then run `node scripts/gen-market-index.mjs`.

## Compatibility

- DeepSeek Harness `^0.3.0-rc.2`
- Linux / macOS (the Rattle toolchain itself supports x86-64 Linux only)
- Requires `bazel` (Bazelisk), and optionally `antt` and `build/rattle`

## License

Apache-2.0. Rattle and AnTT are Copyright 2026 Anthropic PBC; see the repository root [LICENSE](../LICENSE) and the per-project NOTICE files.
