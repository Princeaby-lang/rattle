# ui

The core of a UI library for Rattle, of our own design. The design is [RFC 0058](../../rfcs/0058-front-end.md), and the work is tracked in [#56](https://github.com/openrattleorg/rattle/issues/56).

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
| Rotations, swaps and reversals move the minimum number of rows | `reorders_move_only_the_rows_they_need_to` |
| A keyed conditional can appear or disappear without touching its neighbors | `a_conditional_child_leaves_its_neighbors_alone` |
| Node builders reject repeated keys among siblings | `duplicate_sibling_keys_name_the_key` |
| A batch checks keys against both existing and incoming rows | `a_batch_checks_keys_against_existing_and_new_siblings` |
| A child with the same key and tag in both trees keeps its identity | `keyed_children_found_in_both_are_moved_not_rebuilt` |
| Rendered HTML parses back to the same tree, so no text can open a tag | `rendered_html_parses_back_to_the_same_tree` |

These are tests today, not proofs. The files are in Rattle's Rust dialect (`.rs`), so the same source builds with Rattle and with rustc. Each property becomes a contract when its file is renamed to `.rt`, which needs a built Rattle compiler.

## Building a list

Use `child` for individual children and `with_children` for a list.
The latter checks all sibling keys in one pass with a temporary set.
Calling `child` for each keyed row scans the earlier rows each time.
Handle `BuildError::DuplicateKey` when matching builder errors.
Apply a diff once to the tree it was built for. The reference `apply`
checks paths and indices, but does not revalidate sibling keys.

```rust
use ui::element::{Element, Node};

let items = ["tea", "milk"].into_iter().map(|name| {
    let item = Node::new("li").unwrap().key(name).child(Element::text(name)).unwrap();
    Element::node(item)
});
let list = Node::new("ul").unwrap().with_children(items).unwrap();
assert_eq!(list.children().len(), 2);
```

Give optional nodes a key, such as `Node::new("aside")?.key("hint")`.
The diff matches the remaining unkeyed children by their position among
unkeyed siblings. Keys only need to be unique within a parent. See
[Keyed rows](../ui-state/README.md#keyed-rows) for stateful lists.

### How the diff chooses moves

For `[A, B, C, D]` becoming `[B, C, D, A]`, moving A once keeps B, C
and D in place. The same works in the other direction. The diff first
removes missing rows and finds a longest increasing subsequence of the
survivors’ new indices. Those rows stay in order. Each other survivor
moves once, then new rows are inserted. A Fenwick tree tracks how many
rows precede each move without scanning the list again.

For n siblings with fixed-size keys, planning takes O(n log n) time and
O(n) extra space. The cost of applying the edits depends on the renderer.
The reference `apply` shifts elements in a vector on each move.

## Run the tests

```sh
stack/test.sh ui
```

## Renderers

Signals and the app runtime are in [`ui-state`](../ui-state/README.md).
[`ui-web`](../ui-web/README.md) applies the runtime's patches to the browser
DOM using rustc's Wasm target. Rattle's own Wasm backend is tracked in
[#20](https://github.com/openrattleorg/rattle/issues/20).
