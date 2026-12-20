// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

//! An impl shows with any type of its crate that its header names.

use declares::{Counts, Wrapped};

fn main() {
    assert!(Wrapped(implements::Inner).count() == 5);
    assert!(Counts::<implements::Unit>::count(&Wrapped(None)) == 6);
}
