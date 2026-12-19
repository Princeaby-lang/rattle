# stack

Open Rattles' own libraries for building whole apps in Rattle: the front end, the back end and the cloud side. Each one is its own crate in its own folder, so a change to one never touches another, and the repository root stays tidy.

| Crate | What it is | Uses | Tracking |
|---|---|---|---|
| [`ui`](ui/README.md) | Element tree, HTML rendering, diff and patch (like Dioxus's core) | | [#56](https://github.com/openrattles/rattle/issues/56) |
| [`ui-state`](ui-state/README.md) | Signals and the app runtime: messages in, patches out | `ui` | [#56](https://github.com/openrattles/rattle/issues/56) |
| [`http`](http/README.md) | HTTP/1.1 request parsing, responses and routing, with no I/O | | [#69](https://github.com/openrattles/rattle/issues/69) |
| [`json`](json/README.md) | JSON values, strict decode and encode | | [#69](https://github.com/openrattles/rattle/issues/69) |
| [`server`](server/README.md) | The socket: one request per connection, through `http` | `http` | [#69](https://github.com/openrattles/rattle/issues/69) |
| [`notes`](notes/README.md) | Example app using all of the above: a page, a JSON API, a binary | all four | [#69](https://github.com/openrattles/rattle/issues/69) |
| [`cloud`](cloud/README.md) | A 300 KB container of `notes`, smoke-tested in CI on x86-64 and arm64 | `notes` | [#70](https://github.com/openrattles/rattle/issues/70) |

`cloud` is build files, not a Rust crate, so `test.sh` doesn't list it.

## Rules for a crate here

| Rule | Why |
|---|---|
| Rattle's Rust dialect (`.rs`), standard library only | rustc builds it today; renamed to `.rt`, Rattle proves it |
| A crate uses only the crates listed before it in `test.sh` | Dependencies go one way, with no cycles |
| Pure code apart from I/O, and I/O kept in its own crate | Pure code can be proved; I/O is stated as trusted |
| Each claim in a module's doc has a test in `tests.rs` | Tests now, contracts later |

## Build and test

```sh
stack/test.sh              # every crate
stack/test.sh ui-state     # one crate (the crates before it are still built)
stack/controls.py          # negative controls: each planted bug must fail its named test
```

When you add a guard, add a control for it in `stack/controls.py`. Plant the bug a real change could make, such as an off-by-one, a dropped check or a swapped order, and name the one test that must catch it.

CI runs `stack/test.sh` and `stack/controls.py` whenever `stack/` changes (the `stack library tests` job).
