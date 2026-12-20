//! Server-side rendering: an element tree to an HTML string.
//!
//! Owns: escaping and `render_to_string`.
//! Never absorbs: tree building, diffing or any platform call.
//! The property it keeps, tested in `tests.rs` and to become a contract:
//! parsing the output gives back the same tree, so no text can open a tag.

use crate::element::{Element, Node};

/// Escapes text between tags.
pub fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

/// Escapes a double-quoted attribute value.
pub fn escape_attr(value: &str, out: &mut String) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
}

pub fn render_to_string(element: &Element) -> String {
    let mut out = String::new();
    render_into(element, &mut out);
    out
}

fn render_into(element: &Element, out: &mut String) {
    match element {
        Element::Text(text) => escape_text(text, out),
        Element::Node(node) => render_node(node, out),
    }
}

fn render_node(node: &Node, out: &mut String) {
    out.push('<');
    out.push_str(node.tag());
    for (name, value) in node.attrs() {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        escape_attr(value, out);
        out.push('"');
    }
    out.push('>');
    if node.is_void() {
        return;
    }
    for child in node.children() {
        render_into(child, out);
    }
    out.push_str("</");
    out.push_str(node.tag());
    out.push('>');
}
