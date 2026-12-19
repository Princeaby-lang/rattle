# ui-state

Signals and the app runtime for the Rattle UI library: the `ui-state` layer of [RFC 0058](../../rfcs/0058-front-end.md), tracked in [#56](https://github.com/openrattles/rattle/issues/56). It builds on [`ui`](../ui/README.md).

| File | Owns |
|---|---|
| `src/signals.rs` | `Signals<T>`: values that remember who read them, so a write wakes only those readers |
| `src/runtime.rs` | `App` and `Runtime`: messages in, patches out, in the Elm style the RFC prefers for proofs |
| `src/tests.rs` | The properties below |

## What it keeps

| Property | Checked by |
|---|---|
| A write wakes every reader of that signal once, in the order they first read it, and no one else | `signals_wake_exactly_their_readers_in_order`, against a plain model over 400 generated runs |
| A handle to a dropped signal never reads the value that took its slot | `a_dropped_handle_never_reads_the_value_that_reused_its_slot` |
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

## Run the tests

```sh
stack/test.sh ui-state
```
