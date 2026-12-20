// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

//! Where items, impls and macros may be, and which of them a name means.

#[macro_use(count)]
extern crate shelf as library;

mod bodies;
mod crates;
mod literals;
mod modules;
mod order;
mod words;

fn main() {
    bodies::check();
    crates::check();
    literals::check();
    modules::check();
    order::check();
    words::check();
}
