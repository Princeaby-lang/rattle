// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

trait spec {}

// Here it takes `spec {}` for a clause, and the next block for the body.
fn main() {
    #[cfg(test)]
    fn helper<T>() where T: Copy + spec {}
    { unreachable!(); }
}
