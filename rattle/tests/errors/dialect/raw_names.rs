// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `r#` is forbidden only before `_`, `crate`, `self`, `Self`, and `super` (in names and lifetimes).

fn of_paths() {
    let r#self = 1;
    let r#crate = 2;
    let r#super = 3;
    let r#Self = 4;
    let r#_ = 5;
}

fn of_lifetimes<'r#self>(x: &'r#self u8) -> &'r#self u8 {
    x
}
