//! `ui_state`: signals and the app runtime for the Rattle UI library.
//! See rfcs/0058-front-end.md (the `ui-state` layer) and issue #56.
//!
//! Owns: state that changes over time. `signals` tracks who read what, so a
//! write wakes only those readers. `reactive` runs memos and schedules effects
//! for the renderer to flush after applying patches. `runtime` runs an app's
//! messages and turns each new view into patches with `ui::diff`.
//! `boundary` keeps render errors local to a subtree and supports retry.
//!
//! Like `ui`, these files are Rattle's Rust dialect (`.rs`), so rustc builds
//! them today; contracts come when a file is renamed to `.rt`.

pub mod action;
pub mod boundary;
pub mod context;
pub mod events;
pub mod keyed;
pub mod lifecycle;
pub mod reactive;
pub mod resource;
pub mod router;
pub mod runtime;
pub mod signals;
pub mod suspense;

#[cfg(test)]
mod tests;
