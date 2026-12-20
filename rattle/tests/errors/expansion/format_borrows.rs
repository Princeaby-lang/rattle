// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

use std::fmt::Write;

fn bump(x: &mut u32) -> u32 {
    *x += 1;
    *x
}

fn changes_an_argument(mut x: u32, text: &mut String) {
    write!(text, "{} {}", x, bump(&mut x)).unwrap();
}

fn main() {}
