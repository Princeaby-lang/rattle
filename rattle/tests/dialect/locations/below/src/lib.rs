// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

use std::panic::Location;

#[track_caller]
pub fn here() -> String {
    Location::caller().to_string()
}

#[track_caller]
pub fn passed_on() -> String {
    here()
}

pub fn own<T>(_: T) -> String {
    here()
}
