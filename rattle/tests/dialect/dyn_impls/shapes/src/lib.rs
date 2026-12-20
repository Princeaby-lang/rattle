// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

//! A `dyn` whose methods another crate calls.

pub trait Shape {
    fn sides(&self) -> u32;
}

impl dyn Shape {
    pub fn is_closed(&self) -> bool {
        self.sides() >= Self::fewest()
    }

    fn fewest() -> u32 {
        3
    }
}
