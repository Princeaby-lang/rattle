// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

pub trait Counts<Unit> {
    fn count(&self) -> u32;
}

pub struct Wrapped<T>(pub T);
