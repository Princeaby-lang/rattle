# stack

Open Rattle's own libraries for building whole apps in Rattle: the front end, the back end and the cloud side. Each one is its own crate in its own folder, so a change to one never touches another, and the repository root stays tidy.

| Crate | What it is | Uses | Tracking |
|---|---|---|---|
| [`ui`](ui/README.md) | Element tree, HTML rendering, diff and patch (the core of a UI library) | | [#56](https://github.com/openrattleorg/rattle/issues/56) |
| [`ui-state`](ui-state/README.md) | Signals and the app runtime: messages in, patches out | `ui` | [#56](https://github.com/openrattleorg/rattle/issues/56) |
| [`http`](http/README.md) | HTTP/1.1 request parsing, responses and routing, with no I/O | | [#69](https://github.com/openrattleorg/rattle/issues/69) |
| [`ws`](ws/README.md) | WebSockets (RFC 6455): the server's handshake, frames in any split, UTF-8 and close checks, the closing handshake; no socket yet | `http` | [#274](https://github.com/openrattleorg/rattle/issues/274) |
| [`json`](json/README.md) | JSON values, strict decode and encode | | [#69](https://github.com/openrattleorg/rattle/issues/69) |
| [`ui-web`](ui-web/README.md) | Browser renderer for WebAssembly apps, with a counter and a size check | `ui`, `ui-state`, `json` | [#259](https://github.com/openrattleorg/rattle/issues/259) |
| [`server`](server/README.md) | The socket: many requests per connection, through `http` | `http` | [#69](https://github.com/openrattleorg/rattle/issues/69) |
| [`metrics`](metrics/README.md) | Counters, gauges and histograms in the Prometheus text format, alive and ready checks, and a wrapper that counts requests by route | `http`, `server` | [#288](https://github.com/openrattleorg/rattle/issues/288) |
| [`client`](client/README.md) | HTTP/1.1 client: plain `http://` only (no TLS yet), one request per connection, with limits and a deadline | `http`, `server` (tests only) | [#280](https://github.com/openrattleorg/rattle/issues/280) |
| [`log`](log/README.md) | Structured JSON logs, a sink, one line for each request, and W3C traces | `http`, `json`, `server` | [#283](https://github.com/openrattleorg/rattle/issues/283) |
| [`files`](files/README.md) | Static files: `ETag`, conditional requests, `Range`, nothing outside the folder | `http`, `server` | [#275](https://github.com/openrattleorg/rattle/issues/275) |
| [`middleware`](middleware/README.md) | Layers around handlers (a function from handler to handler), and CORS | `http`, `server` | [#276](https://github.com/openrattleorg/rattle/issues/276) |
| [`notes`](notes/README.md) | Example app using all of the above: a page, a JSON API, a binary | all four | [#69](https://github.com/openrattleorg/rattle/issues/69) |
| [`cloud`](cloud/README.md) | A 300 KB container of `notes`, smoke-tested in CI on x86-64 and arm64 | `notes` | [#70](https://github.com/openrattleorg/rattle/issues/70) |
| [`crypto`](crypto/README.md) | SHA-2 (256/512), HMAC-SHA-256 and constant-time compare | | [#385](https://github.com/openrattleorg/rattle/pull/385) |
| [`session`](session/README.md) | Cookies (RFC 6265 and its successor) and signed sessions: strict base64url, `Set-Cookie` with safe defaults, HMAC-signed values with expiry and key rotation | `http`, `crypto`, `server` (tests only) | [#277](https://github.com/openrattleorg/rattle/issues/277) |
| [`postgres`](postgres/README.md) | PostgreSQL client: SCRAM-SHA-256 sign-in, parameters apart from the SQL, no TLS yet | `crypto` | [#282](https://github.com/openrattleorg/rattle/issues/282) |
| [`buzztail`](buzztail/README.md) | The package manager's command half: `pack`, `add`, `proof-status` (a Python script for now; tests in `tests/`) | | [#513](https://github.com/openrattleorg/rattle/pull/513) |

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
