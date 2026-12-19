//! Diffing: the patches that turn one tree into another.
//!
//! Owns: `Patch`, `diff` and `apply`.
//! Never absorbs: rendering or any platform call; a renderer turns each
//! patch into DOM or native calls, and only that step is trusted.
//! The properties it keeps, tested in `tests.rs` and to become contracts:
//! `apply(a, diff(a, b)) == b`, and a keyed child found in both trees is
//! moved, never rebuilt.

use crate::element::{Element, Node};

/// A path is the child index at each level, from the root.
pub type Path = Vec<usize>;

#[derive(Clone, Debug, PartialEq)]
pub enum Patch {
    Replace { path: Path, with: Element },
    SetText { path: Path, text: String },
    SetAttrs { path: Path, attrs: Vec<(String, String)> },
    Insert { path: Path, index: usize, child: Element },
    Remove { path: Path, index: usize },
    Move { path: Path, from: usize, to: usize },
}

/// Why a patch can't be applied: it names a path the tree doesn't have.
#[derive(Clone, Debug, PartialEq)]
pub struct BadPath(pub Path);

/// The patches that turn `old` into `new`, in the order to apply them.
pub fn diff(old: &Element, new: &Element) -> Vec<Patch> {
    let mut patches = Vec::new();
    diff_at(old, new, &mut Vec::new(), &mut patches);
    patches
}

fn diff_at(old: &Element, new: &Element, path: &mut Path, out: &mut Vec<Patch>) {
    match (old, new) {
        (Element::Text(a), Element::Text(b)) => {
            if a != b {
                out.push(Patch::SetText { path: path.clone(), text: b.clone() });
            }
        }
        (Element::Node(a), Element::Node(b)) if a.tag() == b.tag() && a.key_of() == b.key_of() => {
            if a.attrs() != b.attrs() {
                out.push(Patch::SetAttrs { path: path.clone(), attrs: b.attrs().to_vec() });
            }
            diff_children(a, b, path, out);
        }
        _ => out.push(Patch::Replace { path: path.clone(), with: new.clone() }),
    }
}

fn diff_children(old: &Node, new: &Node, path: &mut Path, out: &mut Vec<Patch>) {
    let keyed = match (unique_keys(old.children()), unique_keys(new.children())) {
        (Some(a), Some(b)) => Some((a, b)),
        _ => None,
    };
    // After this, child i of the live tree lines up with new child i.
    let matched: Vec<Option<&Element>> = match keyed {
        Some((old_keys, new_keys)) => reorder_keyed(old.children(), old_keys, new_keys, new, path, out),
        None => resize_by_index(old.children(), new.children(), path, out),
    };
    for (i, (before, after)) in matched.iter().zip(new.children()).enumerate() {
        if let Some(before) = before {
            path.push(i);
            diff_at(before, after, path, out);
            path.pop();
        }
    }
}

/// Every child's key, when all children are nodes with distinct keys.
fn unique_keys(children: &[Element]) -> Option<Vec<&str>> {
    let mut keys: Vec<&str> = Vec::new();
    for child in children {
        let key = match child {
            Element::Node(node) => node.key_of()?,
            Element::Text(_) => return None,
        };
        if keys.contains(&key) {
            return None;
        }
        keys.push(key);
    }
    if keys.is_empty() { None } else { Some(keys) }
}

fn resize_by_index<'a>(
    old: &'a [Element],
    new: &[Element],
    path: &Path,
    out: &mut Vec<Patch>,
) -> Vec<Option<&'a Element>> {
    for index in (new.len()..old.len()).rev() {
        out.push(Patch::Remove { path: path.clone(), index });
    }
    for index in old.len()..new.len() {
        out.push(Patch::Insert { path: path.clone(), index, child: new[index].clone() });
    }
    (0..new.len()).map(|i| old.get(i)).collect()
}

fn reorder_keyed<'a>(
    old: &'a [Element],
    old_keys: Vec<&str>,
    new_keys: Vec<&str>,
    new: &Node,
    path: &Path,
    out: &mut Vec<Patch>,
) -> Vec<Option<&'a Element>> {
    // The live list of (key, old index), kept in step with each patch.
    let mut live: Vec<(&str, usize)> = Vec::new();
    for (i, key) in old_keys.iter().enumerate() {
        live.push((key, i));
    }
    for index in (0..live.len()).rev() {
        if !new_keys.contains(&live[index].0) {
            out.push(Patch::Remove { path: path.clone(), index });
            live.remove(index);
        }
    }
    let mut matched = Vec::new();
    for (to, key) in new_keys.iter().enumerate() {
        match live.iter().position(|(k, _)| k == key) {
            Some(from) => {
                if from != to {
                    out.push(Patch::Move { path: path.clone(), from, to });
                    let entry = live.remove(from);
                    live.insert(to, entry);
                }
                matched.push(Some(&old[live[to].1]));
            }
            None => {
                out.push(Patch::Insert { path: path.clone(), index: to, child: new.children()[to].clone() });
                live.insert(to, (key, usize::MAX));
                matched.push(None);
            }
        }
    }
    matched
}

/// Applies patches in order. A patch that names a missing path is refused,
/// and the tree is left as the patches before it made it.
pub fn apply(tree: &mut Element, patches: &[Patch]) -> Result<(), BadPath> {
    for patch in patches {
        apply_one(tree, patch)?;
    }
    Ok(())
}

fn apply_one(tree: &mut Element, patch: &Patch) -> Result<(), BadPath> {
    match patch {
        Patch::Replace { path, with } => *at(tree, path)? = with.clone(),
        Patch::SetText { path, text } => match at(tree, path)? {
            Element::Text(old) => *old = text.clone(),
            Element::Node(_) => return Err(BadPath(path.clone())),
        },
        Patch::SetAttrs { path, attrs } => node_at(tree, path)?.set_attrs(attrs.clone()),
        Patch::Insert { path, index, child } => {
            let children = node_at(tree, path)?.children_mut();
            if *index > children.len() {
                return Err(BadPath(path.clone()));
            }
            children.insert(*index, child.clone());
        }
        Patch::Remove { path, index } => {
            let children = node_at(tree, path)?.children_mut();
            if *index >= children.len() {
                return Err(BadPath(path.clone()));
            }
            children.remove(*index);
        }
        Patch::Move { path, from, to } => {
            let children = node_at(tree, path)?.children_mut();
            if *from >= children.len() || *to >= children.len() {
                return Err(BadPath(path.clone()));
            }
            let child = children.remove(*from);
            children.insert(*to, child);
        }
    }
    Ok(())
}

fn at<'a>(tree: &'a mut Element, path: &Path) -> Result<&'a mut Element, BadPath> {
    let mut here = tree;
    for &i in path {
        here = match here {
            Element::Node(node) => node.children_mut().get_mut(i).ok_or_else(|| BadPath(path.clone()))?,
            Element::Text(_) => return Err(BadPath(path.clone())),
        };
    }
    Ok(here)
}

fn node_at<'a>(tree: &'a mut Element, path: &Path) -> Result<&'a mut Node, BadPath> {
    match at(tree, path)? {
        Element::Node(node) => Ok(node),
        Element::Text(_) => Err(BadPath(path.clone())),
    }
}
