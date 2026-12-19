//! `ui_state`: signals and the app runtime for the Rattle UI library.
//! See rfcs/0058-front-end.md (the `ui-state` layer) and issue #56.
//!
//! Owns: state that changes over time. `signals` tracks who read what, so a
//! write wakes only those readers; `runtime` runs an app's messages and turns
//! each new view into patches with `ui::diff`. Both are pure: no I/O and no
//! platform call, so they can be proved.
//!
//! Like `ui`, these files are Rattle's Rust dialect (`.rs`), so rustc builds
//! them today; contracts come when a file is renamed to `.rt`.

pub mod runtime;
pub mod signals;

#[cfg(test)]
mod tests;
