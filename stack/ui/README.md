# ui

The core of a UI library for Rattle, inspired by Rust's [Dioxus](https://dioxuslabs.com/). The design is [RFC 0058](../../rfcs/0058-front-end.md), and the work is tracked in [#56](https://github.com/openrattles/rattle/issues/56).

| File | Owns |
|---|---|
| `src/element.rs` | The element tree: text and nodes, keys, and name checks |
| `src/render.rs` | Server-side rendering to HTML, with escaping |
| `src/diff.rs` | `diff` and `apply`: the patches that turn one tree into another |
| `src/tests.rs` | The properties below, checked on thousands of generated trees |

## What it keeps

| Property | Checked by |
|---|---|
| `apply(a, diff(a, b)) == b` | `applying_the_diff_gives_the_new_tree` |
| A keyed child found in both trees is moved, never rebuilt | `keyed_children_found_in_both_are_moved_not_rebuilt` |
| Rendered HTML parses back to the same tree, so no text can open a tag | `rendered_html_parses_back_to_the_same_tree` |

These are tests today, not proofs. The files are in Rattle's Rust dialect (`.rs`), so the same source builds with Rattle and with rustc. Each property becomes a contract when its file is renamed to `.rt`, which needs a built Rattle compiler.

## Run the tests

```sh
stack/test.sh ui
```

## Next

Signals and the app runtime are in [`ui-state`](../ui-state/README.md). Next is a browser renderer, once the wasm target lands ([#20](https://github.com/openrattles/rattle/issues/20)). See the RFC's plan.
