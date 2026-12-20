//! Whole-crate properties over generated trees: the claims the module docs
//! make, checked here until they are contracts.

use crate::diff::{apply, diff, Patch};
use crate::element::{BuildError, Element, Node};
use crate::render::render_to_string;

/// A small deterministic generator, so a failure reproduces from its seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const TEXTS: [&str; 8] = ["", "a", "<b>", "&amp;", "\"q\" 'a'", "</div>", "x > y", "é ✓"];
const TAGS: [&str; 4] = ["div", "span", "li", "br"];

fn tree(rng: &mut Rng, depth: u32) -> Element {
    if depth == 0 || rng.below(4) == 0 {
        return Element::text(TEXTS[rng.below(8) as usize]);
    }
    let mut node = Node::new(TAGS[rng.below(4) as usize]).unwrap();
    if rng.below(2) == 0 {
        node = node.attr("class", TEXTS[rng.below(8) as usize]).unwrap();
    }
    if node.is_void() {
        return Element::node(node);
    }
    let keyed = rng.below(2) == 0;
    let mut keys: Vec<u64> = (0..6).collect();
    for _ in 0..rng.below(5) {
        let child = if keyed {
            let key = keys.remove(rng.below(keys.len() as u64) as usize);
            let tag = TAGS[rng.below(3) as usize];
            let inner = Node::new(tag).unwrap().key(&key.to_string());
            Element::node(inner.child(tree(rng, depth - 1)).unwrap())
        } else {
            tree(rng, depth - 1)
        };
        node = node.child(child).unwrap();
    }
    Element::node(node)
}

#[test]
fn applying_the_diff_gives_the_new_tree() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for case in 0..5000 {
        let a = tree(&mut rng, 4);
        let b = tree(&mut rng, 4);
        let mut live = a.clone();
        apply(&mut live, &diff(&a, &b)).unwrap_or_else(|e| panic!("case {case}: {e:?}"));
        assert_eq!(live, b, "case {case}");
    }
}

#[test]
fn equal_trees_give_no_patches() {
    let mut rng = Rng(7);
    for _ in 0..1000 {
        let a = tree(&mut rng, 4);
        assert_eq!(diff(&a, &a.clone()), Vec::new());
    }
}

fn list(keys: &[&str]) -> Element {
    let mut ul = Node::new("ul").unwrap();
    for key in keys {
        let li = Node::new("li").unwrap().key(key).child(Element::text(key)).unwrap();
        ul = ul.child(Element::node(li)).unwrap();
    }
    Element::node(ul)
}

#[test]
fn keyed_children_found_in_both_are_moved_not_rebuilt() {
    let a = list(&["a", "b", "c", "d"]);
    let b = list(&["d", "b", "e", "a"]);
    let patches = diff(&a, &b);
    for patch in &patches {
        match patch {
            Patch::Insert { child: Element::Node(n), .. } => assert_eq!(n.key_of(), Some("e")),
            Patch::Replace { .. } | Patch::SetText { .. } => panic!("rebuilt: {patch:?}"),
            _ => {}
        }
    }
    let mut live = a.clone();
    apply(&mut live, &patches).unwrap();
    assert_eq!(live, b);
}

#[test]
fn reorders_move_only_the_rows_they_need_to() {
    let a = list(&["a", "b", "c", "d", "e"]);
    for (keys, moves) in [
        (["b", "c", "d", "e", "a"], 1),
        (["e", "a", "b", "c", "d"], 1),
        (["e", "b", "c", "d", "a"], 2),
        (["a", "d", "b", "e", "c"], 2),
        (["e", "d", "c", "b", "a"], 4),
    ] {
        let b = list(&keys);
        let patches = diff(&a, &b);
        assert_eq!(patches.len(), moves);
        assert!(patches.iter().all(|p| matches!(p, Patch::Move { .. })));
        let mut live = a.clone();
        apply(&mut live, &patches).unwrap();
        assert_eq!(live, b);
    }
}

#[test]
fn a_conditional_child_leaves_its_neighbors_alone() {
    let node = Node::new("section").unwrap().child(Element::text("start")).unwrap();
    let note = Element::node(Node::new("aside").unwrap().key("note"));
    let with = node.clone().child(note.clone()).unwrap();
    let end = Element::node(Node::new("input").unwrap());
    let a = Element::node(node.child(end.clone()).unwrap());
    let b = Element::node(with.child(end).unwrap());
    assert_eq!(diff(&a, &b), [Patch::Insert { path: vec![], index: 1, child: note }]);
    assert_eq!(diff(&b, &a), [Patch::Remove { path: vec![], index: 1 }]);
}

#[test]
fn duplicate_sibling_keys_name_the_key() {
    let item = Element::node(Node::new("li").unwrap().key("same"));
    let parent = Node::new("ul").unwrap().child(item.clone()).unwrap();
    let result = parent.child(item);
    assert_eq!(result, Err(BuildError::DuplicateKey("same".into())));
}

#[test]
fn a_batch_checks_keys_against_existing_and_new_siblings() {
    let item = |key: &str| Element::node(Node::new("li").unwrap().key(key));
    let list = Node::new("ul").unwrap().child(item("first")).unwrap();
    for key in ["first", "next"] {
        let rows = [item("next"), Element::text("gap"), item(key)];
        assert_eq!(list.clone().with_children(rows), Err(BuildError::DuplicateKey(key.into())));
    }
}

#[test]
fn a_batch_preserves_unkeyed_siblings_and_their_order() {
    let label = Element::text("Tasks");
    let field = Element::node(Node::new("input").unwrap());
    let row = Element::node(Node::new("label").unwrap().key("draft"));
    let children = [field.clone(), row, Element::text("end"), field];
    let list = Node::new("section").unwrap().child(label).unwrap();
    let mut expected = list.clone();
    for child in children.clone() {
        expected = expected.child(child).unwrap();
    }
    assert_eq!(list.with_children(children), Ok(expected));
}

#[test]
fn a_void_node_accepts_only_an_empty_batch() {
    let br = Node::new("BR").unwrap();
    assert_eq!(br.clone().with_children([]), Ok(br.clone()));
    assert_eq!(br.with_children([Element::text("")]), Err(BuildError::ChildOfVoid("br".into())));
}

#[test]
fn a_patch_on_a_missing_path_is_refused() {
    let mut live = list(&["a"]);
    let bad = [Patch::Remove { path: vec![5], index: 0 }];
    assert!(apply(&mut live, &bad).is_err());
    assert_eq!(live, list(&["a"]));
}

/// A strict parser for the HTML that `render_to_string` writes. It is the
/// test's oracle, written apart from the renderer.
fn parse(html: &str) -> Vec<Element> {
    let chars: Vec<char> = html.chars().collect();
    let mut at = 0;
    let out = parse_children(&chars, &mut at, None);
    assert_eq!(at, chars.len(), "trailing input in {html:?}");
    out
}

fn parse_children(s: &[char], at: &mut usize, close: Option<&str>) -> Vec<Element> {
    let mut out = Vec::new();
    loop {
        if *at == s.len() {
            assert!(close.is_none(), "unclosed {close:?}");
            return out;
        }
        if s[*at] == '<' && s.get(*at + 1) == Some(&'/') {
            let end = s[*at..].iter().position(|&c| c == '>').unwrap() + *at;
            let name: String = s[*at + 2..end].iter().collect();
            assert_eq!(Some(name.as_str()), close, "wrong close tag");
            *at = end + 1;
            return out;
        }
        if s[*at] == '<' {
            out.push(Element::node(parse_node(s, at)));
        } else {
            let start = *at;
            while *at < s.len() && s[*at] != '<' {
                assert!(s[*at] != '>', "raw > in text");
                *at += 1;
            }
            out.push(Element::text(&unescape(&s[start..*at])));
        }
    }
}

fn parse_node(s: &[char], at: &mut usize) -> Node {
    *at += 1;
    let tag = take_name(s, at);
    let mut node = Node::new(&tag).unwrap();
    while s[*at] == ' ' {
        *at += 1;
        let name = take_name(s, at);
        assert_eq!(&s[*at..*at + 2], &['=', '"']);
        *at += 2;
        let start = *at;
        while s[*at] != '"' {
            assert!(!"<>'".contains(s[*at]), "raw quote or bracket in attribute");
            *at += 1;
        }
        node = node.attr(&name, &unescape(&s[start..*at])).unwrap();
        *at += 1;
    }
    assert_eq!(s[*at], '>');
    *at += 1;
    if node.is_void() {
        return node;
    }
    for child in parse_children(s, at, Some(&tag)) {
        node = node.child(child).unwrap();
    }
    node
}

fn take_name(s: &[char], at: &mut usize) -> String {
    let start = *at;
    while s[*at].is_ascii_alphanumeric() || s[*at] == '-' {
        *at += 1;
    }
    s[start..*at].iter().collect()
}

fn unescape(s: &[char]) -> String {
    let text: String = s.iter().collect();
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

/// Adjacent text children merge when parsed, as in a browser, so compare
/// against the tree with them merged.
fn merge_text(e: &Element) -> Element {
    match e {
        Element::Text(_) => e.clone(),
        Element::Node(n) => {
            let mut out = Node::new(n.tag()).unwrap();
            for (k, v) in n.attrs() {
                out = out.attr(k, v).unwrap();
            }
            let mut pending: Option<String> = None;
            for child in n.children() {
                match child {
                    Element::Text(t) => pending.get_or_insert_with(String::new).push_str(t),
                    other => {
                        if let Some(t) = pending.take().filter(|t| !t.is_empty()) {
                            out = out.child(Element::text(&t)).unwrap();
                        }
                        out = out.child(merge_text(other)).unwrap();
                    }
                }
            }
            if let Some(t) = pending.filter(|t| !t.is_empty()) {
                out = out.child(Element::text(&t)).unwrap();
            }
            Element::node(out)
        }
    }
}

/// Keys aren't rendered, so drop them before comparing.
fn without_keys(e: &Element) -> Element {
    match e {
        Element::Text(_) => e.clone(),
        Element::Node(n) => {
            let mut out = Node::new(n.tag()).unwrap();
            for (k, v) in n.attrs() {
                out = out.attr(k, v).unwrap();
            }
            for child in n.children() {
                out = out.child(without_keys(child)).unwrap();
            }
            Element::node(out)
        }
    }
}

#[test]
fn rendered_html_parses_back_to_the_same_tree() {
    let mut rng = Rng(42);
    for case in 0..5000 {
        let Element::Node(root) = tree(&mut rng, 4) else { continue };
        let expected = merge_text(&without_keys(&Element::node(root.clone())));
        let html = render_to_string(&Element::node(root));
        assert_eq!(parse(&html), vec![expected], "case {case}: {html}");
    }
}

#[test]
fn text_cannot_open_a_tag() {
    let p = Node::new("p").unwrap().attr("title", "\"><script>").unwrap();
    let p = p.child(Element::text("<script>alert(1)</script>")).unwrap();
    let html = render_to_string(&Element::node(p));
    assert_eq!(html, "<p title=\"&quot;&gt;&lt;script&gt;\">&lt;script&gt;alert(1)&lt;/script&gt;</p>");
}
