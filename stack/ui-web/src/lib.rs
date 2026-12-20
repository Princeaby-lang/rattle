//! A single app per WebAssembly instance. The first frame is a tree.
//! Later frames contain just the patches from the existing runtime.
//! Only the JavaScript host touches the DOM.

use json::{Value, encode};
use std::cell::RefCell;
use ui::diff::Patch;
use ui::element::Element;
use ui_state::events::{Event, EventResult};
use ui_state::runtime::{App, Runtime};

pub mod hydration;

fn string(s: &str) -> Value {
    Value::String(s.to_owned())
}

fn attributes(attrs: &[(String, String)]) -> Value {
    Value::Object(attrs.iter().map(|(k, v)| (k.clone(), string(v))).collect())
}

fn tree(element: &Element) -> Value {
    match element {
        Element::Text(s) => string(s),
        Element::Node(n) => Value::Array(vec![
            string(n.tag()),
            attributes(n.attrs()),
            Value::Array(n.children().iter().map(tree).collect()),
        ]),
    }
}

// Paths use child-node indices (including text). All wasm32 indices fit
// exactly in a JavaScript number. Keys stay on the Rust side of the diff.
fn patch(change: &Patch) -> Value {
    let index = |i: &usize| Value::Number(*i as f64);
    let path = |p: &[usize]| Value::Array(p.iter().map(index).collect());
    Value::Array(match change {
        Patch::Replace { path: p, with } => vec![string("replace"), path(p), tree(with)],
        Patch::SetText { path: p, text } => vec![string("text"), path(p), string(text)],
        Patch::SetAttrs { path: p, attrs } => vec![string("attrs"), path(p), attributes(attrs)],
        Patch::Insert {
            path: p,
            index: at,
            child,
        } => {
            vec![string("insert"), path(p), index(at), tree(child)]
        }
        Patch::Remove { path: p, index: at } => vec![string("remove"), path(p), index(at)],
        Patch::Move { path: p, from, to } => vec![string("move"), path(p), index(from), index(to)],
    })
}

// Read the fixed-width fields directly. Web views send no JSON numbers,
// so this side of the bridge needs no floating-point parser.
fn word(input: &mut &[u8]) -> Option<u32> {
    let (bytes, rest) = input.split_first_chunk::<4>()?;
    *input = rest;
    Some(u32::from_le_bytes(*bytes))
}

// Kind and path length, then child indices followed by the payload.
// Kinds follow the events array in ui.js. Click coordinates are signed.
fn event(mut input: &[u8]) -> Option<(Vec<usize>, Event<'_>)> {
    let kind = word(&mut input)?;
    let count = word(&mut input)? as usize;
    if count > input.len() / 4 {
        return None;
    }
    let mut path = Vec::with_capacity(count);
    for _ in 0..count {
        path.push(word(&mut input)? as usize);
    }
    let event = match kind {
        0 if input.len() == 8 => Event::Click {
            x: word(&mut input)? as i32,
            y: word(&mut input)? as i32,
        },
        1 => Event::Input {
            value: std::str::from_utf8(input).ok()?,
        },
        2 if input.is_empty() => Event::Submit,
        3 => Event::KeyDown {
            key: std::str::from_utf8(input).ok()?,
        },
        _ => return None,
    };
    Some((path, event))
}

type Dispatch = dyn FnMut(&[usize], Event<'_>) -> EventResult;

struct Page {
    dispatch: Box<Dispatch>,
    bytes: Vec<u8>,
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

/// Call from the app's exported ui_start. Returns the initial frame length.
pub fn start<A: App + 'static>(state: A::State) -> usize {
    let mut app = Runtime::<A>::new(state);
    let bytes = encode(&tree(app.shown())).into_bytes();
    let len = bytes.len();
    PAGE.set(Some(Page {
        dispatch: Box::new(move |path, event| app.event_at(path, event)),
        bytes,
    }));
    len
}

// The host reads or writes exactly len bytes before its next call. Rust
// owns the buffer throughout, including when WebAssembly memory grows.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ui_bytes(len: usize) -> *mut u8 {
    PAGE.with_borrow_mut(|slot| {
        let Some(page) = slot else {
            return std::ptr::null_mut();
        };
        page.bytes.resize(len, 0);
        page.bytes.as_mut_ptr()
    })
}

// A malformed request returns zero. For a runaway dispatch, the host
// still gets cancellation flags, but the patch list is null.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ui_event() -> usize {
    PAGE.with_borrow_mut(|slot| {
        let Some(page) = slot else { return 0 };
        let Some((path, event)) = event(&page.bytes) else {
            return 0;
        };
        let result = (page.dispatch)(&path, event);
        let changes = match result.patches {
            Ok(changes) => Value::Array(changes.iter().map(patch).collect()),
            Err(_) => Value::Null,
        };
        page.bytes = encode(&Value::Array(vec![
            Value::Bool(result.control.propagation_stopped()),
            Value::Bool(result.control.default_prevented()),
            changes,
        ]))
        .into_bytes();
        page.bytes.len()
    })
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ui_stop() {
    hydration::SEED.set(Vec::new());
    PAGE.set(None);
}

#[cfg(test)]
mod tests;
