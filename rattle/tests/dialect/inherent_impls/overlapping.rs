// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

pub struct Pair<A, B>(A, B);

impl<T> Pair<T, T> {
    pub fn swap(&self) {}
}

impl<T> Pair<u8, T> {
    pub fn swap(&self) {}
}
