# ui-state

Signals and the app runtime for the Rattle UI library: the `ui-state` layer of [RFC 0058](../../rfcs/0058-front-end.md), tracked in [#56](https://github.com/openrattleorg/rattle/issues/56). It builds on [`ui`](../ui/README.md).

| File | Owns |
|---|---|
| [`src/action.rs`](src/action.rs) | `Action` starts tasks on demand and signals pending, success or failure |
| [`src/context.rs`](src/context.rs) | `Context` shares values with descendants by type |
| `src/signals.rs` | `Signals<T>`: values that remember who read them, so a write wakes only those readers |
| [`src/reactive.rs`](src/reactive.rs) | `Reactive<T>` tracks memo and effect inputs, settles derived values and runs effects after a view update |
| [`src/suspense.rs`](src/suspense.rs) | Show a placeholder while a region waits for its resources |
| [`src/resource.rs`](src/resource.rs) | `Resource` tracks inputs and polls the current async load |
| [`src/boundary.rs`](src/boundary.rs) | `Boundary<E>` keeps one subtree or its render failure until retry |
| [`src/keyed.rs`](src/keyed.rs) | `Keyed<S>` keeps each row's state across changes to list order |
| [`src/lifecycle.rs`](src/lifecycle.rs) | `Lifecycle` runs mount, ready and destroy hooks for a component tree |
| [`src/events.rs`](src/events.rs) | Typed event payloads, listener lookup and cancellation |
| [`src/router.rs`](src/router.rs) | Typed routes, links and in-memory history |
| `src/runtime.rs` | `App` and `Runtime`: messages in, patches out, in the Elm style the RFC prefers for proofs |
| `src/tests.rs` and [`src/tests/`](src/tests/) | The properties below |

## What it keeps

| Property | Checked by |
|---|---|
| Two quick presses cancel or queue as declared | `a_second_press_cancels_before_starting_the_replacement`, `queued_presses_start_in_order_even_after_an_error` |
| An action wakes its button on pending, failure and success | `the_button_updates_only_when_its_action_changes` |
| Unmount releases a pending task and its queue | `unmount_drops_the_task_and_queued_inputs` |
| A child reads its nearest provider, and switching scopes moves the signal subscription | `descendants_read_the_nearest_provider_of_each_type`, `changing_context_moves_the_effect_subscription` |
| A write wakes every reader of that signal once, in the order they first read it, and no one else | `signals_wake_exactly_their_readers_in_order`, against a plain model over 400 generated runs |
| A handle to a dropped signal never reads the value that took its slot | `a_dropped_handle_never_reads_the_value_that_reused_its_slot` |
| Handles from another component cannot overwrite signals or remove effects | `a_foreign_handle_cannot_mutate_or_drop_the_same_slot`, `handles_from_another_component_cannot_alias_local_slots` |
| One change runs a memo once, even when paths of different lengths meet | `a_memo_runs_once_per_changed_input`, `a_diamond_with_unequal_paths_never_shows_a_partial_update` |
| A memo replaces old subscriptions on a branch change and only wakes readers for a new result | `a_memo_replaces_its_reads_when_the_branch_changes`, `equal_memo_values_do_not_wake_readers` |
| Cleanup runs once before each rerun and on removal | `effect_runs_after_apply_and_cleans_up_before_rerun_and_removal` |
| Effects cannot feed themselves, directly, through a memo or through another effect | `effect_cannot_write_its_own_input`, `effects_cannot_feed_each_other` |
| Two loads reveal one complete view and nested regions settle independently | `two_loads_reveal_one_complete_view`, `a_nested_boundary_can_wait_without_hiding_its_parent` |
| A suspended server region emits its HTML once | `suspended_regions_stream_independently_and_only_once` |
| A new request replaces the old one and unmount cancels a pending load | `only_the_latest_load_is_displayed_and_unmount_cancels_it` |
| A changed input hides a ready value or an error before a replacement runs | `a_changed_input_hides_the_result_before_and_after_the_flush` |
| A failed child shows a fallback while its sibling keeps updating | `failing_child_leaves_its_sibling_live` |
| A reorder keeps each row's state and duplicate keys leave the old list intact | `reordering_preserves_every_row_and_its_state`, `duplicate_keys_do_not_partly_update_a_list` |
| Hooks run once per component, children before parents | `nested_hooks_run_once_children_first` |
| A click bubbles from the button until stopped, with one view update for all signal writes | `a_click_bubbles_from_the_button_unless_stopped` |
| An invalid target cannot trigger ancestor handlers | `invalid_targets_never_trigger_ancestor_handlers` |
| Routes round-trip through links and back/forward visits three pages | `routes_round_trip_and_history_visits_three_pages` |
| Bad links leave history intact and a new branch replaces forward entries | `a_shadowed_or_unrepresentable_link_does_not_change_history`, `a_new_branch_replaces_only_the_forward_entries` |
| The patches turn what was shown into the view of the new state | `patches_turn_what_was_shown_into_the_new_view` |
| Messages, follow-ups included, run first in, first out | `follow_up_messages_run_first_in_first_out` |
| A run that never settles stops at `MAX_MESSAGES` and shows nothing new | `a_run_that_never_settles_stops_and_shows_nothing_new` |

These are tests today, not proofs, as in `ui`.

## An app

An element asks for a message with an attribute such as `data-on-click="add"`. The renderer passes `"add"` to `Runtime::event`, then applies the patches it returns.

```rust
impl App for Counter {
    type State = u32;
    type Msg = ();
    fn update(n: &mut u32, _: (), _: &mut Outbox<()>) { *n += 1 }
    fn view(n: &u32) -> Element { /* a div with the count and a button */ }
    fn message(name: &str) -> Option<()> { (name == "add").then_some(()) }
}
```

## Typed events

For a typed event, the renderer calls `Runtime::event_at` once with the
target's path in the current view. The root is `[]`. Each index counts all
children, including text. The runtime finds the listeners on that path and
calls `App::on_event` from target to root. Its default implementation uses
`App::message` and `App::update` for existing apps.

```rust
use ui::element::{Element, Node};
use ui_state::events::{Control, Event};
use ui_state::runtime::{App, Outbox, Runtime};

struct Editor;
impl App for Editor {
    type State = String;
    type Msg = ();
    fn message(_: &str) -> Option<()> { None }
    fn update(_: &mut String, _: (), _: &mut Outbox<()>) {}
    fn view(text: &String) -> Element {
        let input = Node::new("input").unwrap().attr("data-on-input", "edit").unwrap();
        Element::node(input.attr("value", text).unwrap())
    }
    fn on_event(text: &mut String, name: &str, event: Event, _: &mut Control, _: &mut Outbox<()>) {
        if let ("edit", Event::Input { value }) = (name, event) {
            *text = value.to_owned();
        }
    }
}

let mut app = Runtime::<Editor>::new(String::new());
let result = app.event_at(&[], Event::Input { value: "hello" });
assert_eq!(app.state(), "hello");
assert_eq!(result.patches.unwrap().len(), 1);
```

Use `data-on-click`, `data-on-input`, `data-on-submit` and `data-on-keydown`
for `Click { x, y }`, `Input { value }`, `Submit` and `KeyDown { key }`.
Handlers can write signals and send follow-ups. Follow-ups run after
bubbling, before the single call to `view`. A handler can call
`control.stop_propagation()` to skip ancestors or `control.prevent_default()`
to cancel the native action. The renderer must honor both flags on
`result.control` even if `result.patches` reports `Runaway`.

## Async actions

Call `start` from a button handler. Rendering or subscribing does not
start a task. Use `Policy::CancelPrevious` for a search where only the
last request matters, or `Policy::Queue` to run writes one at a time
in the order they arrived.

```rust
use std::task::{Context, Waker};
use ui_state::action::{Action, Policy, State};

let mut save = Action::new(Policy::Queue, |id: u32| async move {
    Ok::<_, ()>(id)
});
assert_eq!(save.read(7), &State::Idle);
save.start(1);
save.start(2);
assert_eq!(save.take_woken(), [7]);
assert_eq!(save.read(7), &State::Pending);
let mut task = Context::from_waker(Waker::noop());
assert_eq!(*save.poll(&mut task).unwrap(), State::Done(1));
assert_eq!(save.state(), &State::Pending);
assert_eq!(*save.poll(&mut task).unwrap(), State::Done(2));
assert_eq!(save.take_woken(), [7]);
```

The example drives two immediate results by hand. For I/O, poll after
starting and when the renderer's waker fires. A poll can return one
`Done` or `Failed` snapshot. A queue returns intermediate results this
way, then wakes the renderer to poll the next task. The button stays
pending until the queue drains. Read again after each signal wake and
unsubscribe a reader that leaves.

A queue retains each waiting input. Bound submissions in the handler
when needed. Cancellation drops the future, so an I/O adapter must
release its operation on drop. A write already sent may still take effect.

## Error boundaries

Keep one `Boundary` in app state for each subtree that can fail independently.
Return a `Failure` at the component that detects the error and propagate it
with `?`. A parent can call `view` on the nearest boundary to supply a fallback.

```rust
use ui::element::{BuildError, Element, Node};
use ui_state::boundary::{Boundary, Failure};

fn badge(tag: &str) -> Result<Element, Failure<BuildError>> {
    Node::new(tag).map(Element::node).map_err(|error| Failure {
        component: "Badge",
        error,
    })
}

let mut panel = Boundary::new(|| badge("bad tag"));
let fallback = panel.view(|failure| Element::text(failure.component));
assert_eq!(fallback, Element::text("Badge"));
panel.retry(|| badge("span"));
assert_eq!(panel.view(|_| Element::text("failed")), badge("span").unwrap());
```

In `App::update`, call `refresh` when the subtree's inputs change. A failed
child waits for `retry`, so ordinary updates to siblings never retry it. The
fallback can return a button with `data-on-click="retry"` and the app can
handle the event by calling `retry` with the latest inputs. The
[page test](src/tests/boundary.rs) applies the resulting patches.
Boundaries handle explicit render errors. Panics still propagate.

## Memos and effects

Keep a `Reactive<T>` with the component that owns the signals. A memo caches
a calculation. An effect runs after the renderer has applied the view. Both
subscribe to what they read on each run, so switching branches changes which
inputs can wake them.

```rust
use ui_state::reactive::Reactive;

let mut ui = Reactive::new();
let level = ui.signal(40);
let lit = ui.memo(move |cx| i32::from(*cx.read(level).unwrap() >= 50));
let lamp = ui.effect(move |cx| {
    let on = *cx.read(lit).unwrap() == 1;
    println!("lamp on = {on}");
    Some(Box::new(|| println!("disconnect lamp")))
});

ui.after_apply().unwrap(); // after mounting the first view
ui.set(level, 45).unwrap();
ui.after_apply().unwrap(); // still below 50, so the effect stays asleep
ui.set(level, 60).unwrap();
ui.after_apply().unwrap(); // clean up, then turn the lamp on
ui.remove_effect(lamp);    // disconnect once more
```

- Keep handles with their graph. A read from the wrong graph returns `None`,
  a write returns `Error::UnknownSignal` and removing a foreign effect returns
  `false`. Each store gets a unique ID at creation. Updates stay local.
- A memo may read sources and earlier memos. A forward reference returns
  `None`. The output is read-only. `set` settles affected memos in creation
  order, so `peek` sees the new result immediately.
- Call `after_apply` after the initial mount and after applying each set of
  patches. It runs pending effects in registration order. Changes before a
  run coalesce. Removing an effect cancels a pending run. Dropping the graph
  runs any remaining cleanups.
- An effect can queue writes with `cx.set`. Reads still see the values from
  the start of that callback. Its writes land together, last value per signal,
  and can wake other effects in this call.
- A write back to an input returns `Error::Cycle`. The check follows memo
  inputs and all current writers in this `after_apply` call, including
  writes of an unchanged value. If a callback fails, none of its signal
  writes land. Earlier writes stand. Unrun effects remain pending, and
  the failed effect can run again when an input changes.
- A call stops at `MAX_EFFECT_RUNS` with `Error::Runaway` if work remains.
  The limit bounds the number of callbacks, not the work inside each one.

## Async resources

A component keeps a `Resource` for a load that depends on signals or memos.
Read those inputs when building the future. The graph records those reads
and starts the replacement after the next view update.

```rust
use std::task::{Context, Waker};
use ui_state::reactive::Reactive;
use ui_state::resource::State;

let mut ui = Reactive::new();
let id = ui.signal(1);
let mut profile = ui.resource(move |cx| {
    let user = *cx.read(id).unwrap();
    async move { Ok::<_, ()>(format!("User {user}")) }
});
let mut task = Context::from_waker(Waker::noop());
ui.after_apply().unwrap();
ui.set(id, 2).unwrap();
assert!(profile.is_pending(&ui));
ui.after_apply().unwrap();
assert!(profile.poll(&ui, &mut task));
assert_eq!(*profile.state(&ui), State::Ready("User 2".to_owned()));
```

The example completes immediately. For I/O pass the renderer's task
context so the future can wake it. Poll after `after_apply` and on wake.
A `true` return means the view can read a new `Ready` or `Failed` snapshot.
A changed input hides the old result immediately. If effects can write a
load's inputs during `after_apply`, also compare `is_pending` before and
after that call. Redraw on a transition to pending even if no task has
finished.

Dropping the resource cancels its future and the next flush detaches
its effect. Dropping the graph cancels outstanding loads too. Cancellation
drops the future, so the I/O adapter must release its operation on drop.

## Shared context

Keep a `Context` alongside the component tree. Children inherit the current
scope. A provider creates a new scope for its subtree, leaving its siblings
alone. A missing value returns `Missing` with the type's name.

```rust
use ui_state::context::Context;
use ui_state::reactive::Reactive;
use ui_state::signals::Signal;

let mut ui = Reactive::new();
let count = ui.signal(2);
let page = Context::new().provide(count);
let panel = page.provide("Inbox");
let total = *panel.get::<Signal>().unwrap();
let doubled = ui.memo(move |cx| 2 * cx.read(total).unwrap());
ui.set(count, 3).unwrap();
assert_eq!(ui.peek(doubled), Some(&6));
```

Looking up a signal gives its handle. Read it through `cx.read` in the same
graph to subscribe. To provide two signals in one scope, give them distinct
types such as `struct Count(Signal)` and `struct Limit(Signal)`.

## Keyed rows

Keep a `Keyed<S>` in the app state. In `update`, call `sync` with the
display order. The constructor runs only for new keys. Removing a key drops
its state. In `view`, give each row the same key so the renderer moves it.

```rust
use ui::element::{Element, Node};
use ui_state::keyed::Keyed;

let mut drafts = Keyed::default();
drafts.sync(["a", "b"], |_| String::new()).unwrap();
drafts.get_mut("a").unwrap().push_str("in progress");
drafts.sync(["b", "a"], |_| String::new()).unwrap();
let fields = drafts.rows().map(|(key, draft)| {
    let input = Node::new("input").unwrap().key(key).attr("value", draft).unwrap();
    Element::node(input)
});
let form = Node::new("form").unwrap().with_children(fields).unwrap();
assert_eq!(form.children().len(), 2);
assert_eq!(drafts.rows().last().unwrap().1, "in progress");
```

## Suspense

Read resource snapshots inside a view that returns `Poll<Element>`. The
first pending read returns from the view. Loads start in `after_apply`,
so the other resources can still make progress. The nearest `suspense`
call supplies a placeholder. Settled errors reach the component. Keep
resources in the owning component while it waits. Removing the owner
drops its resources and cancels its pending loads.

```rust
use std::task::{Poll, ready};
use ui::element::Element;
use ui_state::resource::State;
use ui_state::suspense::suspense;

fn product(name: &State<String, ()>, price: &State<u32, ()>) -> Poll<Element> {
    let name = ready!(name.settled());
    let price = ready!(price.settled());
    Poll::Ready(match (name, price) {
        (Ok(name), Ok(price)) => Element::text(&format!("{name} costs {price}")),
        _ => Element::text("Unavailable"),
    })
}
let item = product(&State::Ready("Tea".into()), &State::Pending);
let view = suspense(item, || Element::text("Loading"));
assert_eq!(view, Element::text("Loading"));
```

For server rendering, `Region::shell` returns the initial HTML. If it
also returns a region, call `region.resume(|| product(...))` on each
wake. Send the returned HTML as a piece of the response. Each ready region
emits a single template, even if a different region is still waiting.
The browser host is responsible for replacing the matching placeholder
and hydrating the fragment. Give each region a unique name within the page.

For a nested slot, use `Region::element` to get an ordinary child for
the parent view. Wrapping a serialized shell in `Element::text` would
escape the marker. Send the child's template once its parent is in the
page, or buffer it in the browser until that marker appears. The
placeholder is a `div`, so choose a parent that accepts flow content.

## Mount and destroy hooks

Keep a `Lifecycle` with the component across renders. Use the same key for
the same child, including when siblings move. Each phase visits children
before their parent.

```rust
use ui_state::lifecycle::Lifecycle;

let mut page = Lifecycle::new(|| {}, || {}, || {});
page.child("chart", || Lifecycle::new(
    || println!("mount chart"),
    || println!("chart element is ready"),
    || println!("destroy chart"),
));

page.mount();
// The renderer applies the view here.
page.after_apply();
page.remove_child("chart");
```

Call `mount` before each update and `after_apply` only after the view is
in place. Rerendering a live child leaves its hooks alone. Call
`remove_child` when a child leaves, or drop the root to remove the
entire tree. Removal cancels any pending ready hook. Only mounted
components get a destroy call.

## Typed routes

Implement `Route` on a page enum. In the [example](browser/pages.rs),
`["blog", id]` parses the second segment as a `u32` for `Page::Post`.
`Location::parse` accepts rooted paths and ignores queries and fragments.
Unknown paths and invalid parameters go to `Route::not_found`.

Place `pages.rs` beside this example:

```rust
use ui_state::router::{History, Location, Route, href};
mod pages;
use pages::Page;

fn main() {
    let mut history = History::new("/");
    let link = href(&Page::Post(42)).unwrap();
    assert_eq!(link, "/blog/42");
    history.push(Page::Post(42)).unwrap();
    assert_eq!(history.current(), &Location::parse(&link));
    assert!(history.back());
    assert_eq!(history.current().view(), Page::Home.view());
}
```

Give `segments` the original text. `href` escapes each segment and checks
that the resulting path selects the same variant and values. For example,
`Tag("new")` would select `NewTag`, so the link is refused. Empty segments
and the browser's special `.` and `..` segments are also refused.

For the web, use [`browserHistory`](browser/history.js) instead of keeping
a second history in memory. It calls your renderer with `location.pathname`
on startup, on `push(path)` with a path from `href`, and on each `popstate`.
`back()` and `forward()` request browser navigation. Call `dispose()` when
the app leaves.

For direct visits and reloads, serve the app's HTML at page paths such
as `/blog/42`. Unknown page paths also need that HTML to show the app's
not-found view. Keep API and static asset requests separate. Relative
script and Wasm URLs depend on the page path or the document's `<base>`.

The [browser test](browser/test.html) feeds those paths to
the [WebAssembly example](browser/example.rs). Run it with Chrome or
Chromium (set `CHROME` to the executable if needed) and the
`wasm32-unknown-unknown` Rust target:

```sh
python3 -B stack/ui-state/browser/test.py
```

## Run the tests

```sh
stack/test.sh ui-state
```
