//! `ui`: the core of a Rattle UI library, inspired by Rust's Dioxus.
//! See rfcs/0058-front-end.md and issue #56.
//!
//! Owns: the element tree, server-side rendering and diffing. These are pure:
//! no I/O and no platform calls, so they can be proved. Renderers for the
//! browser, desktop and mobile live elsewhere and only read patches.
//!
//! These files are in Rattle's Rust dialect (`.rs`), so the same source also
//! builds with rustc. Contracts come when a file is renamed to `.rt`.

pub mod diff;
pub mod element;
pub mod render;

#[cfg(test)]
mod tests;
