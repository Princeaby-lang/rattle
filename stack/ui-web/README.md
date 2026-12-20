# ui-web

The browser renderer from [RFC 0058](../../rfcs/0058-front-end.md).
The [counter](examples/counter.rs) is an ordinary [ui-state app](../ui-state/README.md).
The same Rust code that builds the native tests runs in the browser through
rustc's `wasm32-unknown-unknown` target. Rattle's own verified Wasm target
is separate work.

## Run the counter

With Python 3, rustc and its `wasm32-unknown-unknown` standard library installed,
build into an empty directory and serve that directory on loopback.

```sh
out=$(mktemp -d)
python3 -B stack/ui-web/build.py "$out"
python3 -u -m http.server --bind 127.0.0.1 --directory "$out" 0
```

Open the URL printed by the server. Click the label or the button. Each click
changes one text node. The [page](examples/index.html) passes the Wasm instance's
exports to `mount(host, exports)`. Call its return value to remove the listeners,
drop the app and clear the host. Each mount owns its host's children and one
Wasm instance. A nested app temporarily owns the children of its host.
If an outer update needs those children, it stops the nested app and
restores the original nodes first. Removing a branch stops its apps too.

## Where the work happens

- The app exports `ui_start` and calls `ui_web::start::<MyApp>(initial_state)`.
  The [Rust side](src/lib.rs) sends the initial tree as JSON. Text is a string.
  An element is `[tag, attributes, children]`. Keys stay in the runtime.
- The [host](ui.js) delegates click, input, submit and keydown events.
  The first two little-endian u32 words give the event kind (0 to 3 in
  that order) and the number of child indices. Each index is a u32.
  A click adds two signed 32-bit coordinates. Input and keydown append
  the value or key as UTF-8. Submit adds nothing. `Runtime::event_at`
  bubbles the event through the tree. The host honors stop and
  prevent-default flags before applying the returned patches. Input
  from a custom element during a patch could target the wrong row.
  The host ignores events fired synchronously by DOM changes in that
  frame. Send an event after the frame instead, e.g. via `queueMicrotask`.
- `ui_bytes(n)` provides a Rust-owned buffer for exactly n bytes until the
  next Wasm call. The host writes the event there and `ui_event()` returns
  the length of the JSON response. A malformed event gives a zero length.
  A runaway dispatch gives a null patch list. Both errors unmount the app.
- Each patch starts with an operation and a path of child indices, counting
  text nodes. Moves reuse the existing DOM node. Attribute changes remove
  stale attributes and write only changed values. On an input, an explicit
  change to the `value` attribute also updates the live value, subject to
  native validation. Use `value=""` to clear a draft. An unchanged or
  omitted value leaves edits alone. File selection stays with the browser.

The browser, Wasm host and DOM calls are trusted. The app controls the tag
names, attribute names and URL or script contexts. The host creates text nodes
directly. It does not sanitize arbitrary markup or attributes. These are tests,
not proofs.

## Tests

```sh
stack/test.sh ui-web
python3 -B stack/controls.py ui-web
python3 -B stack/ui-web/test.py
```

The [native tests](src/tests.rs) check both frame shapes, dispatch and teardown.
The last command also needs Chrome or Chromium. Set `CHROME` to its executable
if needed. The [browser tests](tests.js) run the compiled counter, check its DOM
writes and exercise all six patch kinds, including focus across keyed moves.
The size check requires the sum of the separately gzipped HTML, JS and Wasm
files to stay below 50,000 bytes. No server or package install is needed for
the test.

## Start from server HTML

The [greeting](examples/greeting.rs) compiles twice. On the server,
`hydration::render::<Greeting>(&state)` produces a host containing the view
and one `data-ui-state` attribute. The regular HTML writer escapes the JSON.
Implement [`Hydrate`](src/hydration.rs) to choose what to save and how to
validate it on the client. Include only public data. The snapshot is visible
to the visitor and can be modified before startup.

The Wasm app exports `ui_hydrate`, which calls `hydration::resume::<Greeting>()`.
Serve the [optional hydration module](hydrate.js) beside the normal host.

```js
import {mount} from "./ui.js";
import {hydrate} from "./hydrate.js";

const {instance} = await WebAssembly.instantiateStreaming(fetch("./greeting.wasm"));
const stop = mount(document.querySelector("[data-ui-state]"), instance.exports, {hydrate});
```

Use an independent host for each server-rendered app. The browser restores
state from the snapshot before registering handlers. A missing or invalid
snapshot fails startup and leaves the server view visible. The browser's HTML
parser joins adjacent text nodes and omits empty ones, so the host restores
those boundaries for child-indexed patches.

A visitor can start typing while Wasm loads. After matching the tree,
the host passes changed text, search, telephone and textarea values to
the app's input handlers, including handlers on ancestors. It reads the
current fields in document order, skipping any an earlier handler removed.
If one handler suggests a default for a later field, a pending edit in that
field takes priority. If a patch changes a pending field's identity or
input handler, the host discards the old edit before rebinding the node.
The host sends no synthetic DOM events. Passwords and other input types
are excluded.

An element with a different id is replaced. The same goes
for a field whose name, form owner attribute or input type changed. This
keeps a draft for one field from being replayed to a different field.
Give similar controls distinct ids or names. The host recovers edited
values. It does not reproduce the original keystrokes.

By default a mismatch logs a warning. Pass `{hydrate, report(path, reason) {}}`
to route or silence reports. Paths start at the app root. The host can correct
text or attributes in place, replace an incompatible subtree, and look one
sibling ahead to repair an extra or missing child. It cannot recover keys
from HTML or infer arbitrary reorders.

`python3 -B stack/ui-web/test.py` also runs the native greeting, hydrates
its actual HTML in Chrome and checks that the first click updates the same
text node. It covers pre-existing edits, selection, merged text, malformed
snapshots and local repairs.
