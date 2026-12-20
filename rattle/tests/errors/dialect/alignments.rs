// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

#[repr(align(3))]
struct Odd(u8);

#[repr(align(8192))]
struct Large(u8);

#[repr(align(8))]
enum Either {
    Left,
    Right,
}

#[repr(transparent, align(8))]
struct Both(u8);
