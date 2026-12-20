// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

use std::cell::Cell;

const fn at(index: usize) -> u8 {
    [1, 2][index]
}

thread_local! {
    static FAILS: Cell<u8> = const { Cell::new(at(2)) };
}
