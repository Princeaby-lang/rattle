// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Imports that take, or give, a name that also means something else.

use Digest as Hash;
use u8 as byte;

struct Digest(byte);

mod types {
    pub use bol;
}

mod early {
    use super::types::*;
    use bol as flag;
    use std::assert as check;

    pub fn run() {
        check!(!flag::default());
    }
}

macro_rules! check {
    () => {
        fn checked() -> Hash {
            Hash(byte::MAX)
        }
    };
}

fn main() {
    check! /* It writes an item. */
    ();

    early::run();
    assert!(checked().0 == 255);
}
