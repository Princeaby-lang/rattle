// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

//! An unconfined crate has a static with each file's path. In proofs, its name must differ from
//! that of `file::path`.

pub mod file {
    pub fn path() -> u8 {
        1
    }
}

pub fn next() -> u8 {
    file::path() + 1
}
