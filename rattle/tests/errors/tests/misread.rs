// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

// By the tokens that we know, the first body would end only after `swallowed`.
#[test]
fn first() { call!(x#"say "hi"#); }

pub fn swallowed() {}

#[test]
fn second() { call!(x#"bye" now"#); }
