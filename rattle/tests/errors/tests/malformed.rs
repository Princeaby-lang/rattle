// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

#[cfg(unix, windows)]
fn two() {}

#[cfg(not())]
fn none() {}

#[cfg(some(unix))]
fn unknown() {}

#[cfg(target_pointer_width = 64)]
fn unquoted() {}
