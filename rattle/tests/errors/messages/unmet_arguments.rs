// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

trait Takes<A> {}

trait Narrow: Takes<u8> {}

trait Lends<T>: for<'a> Takes<&'a Self> + Sized {}

impl Takes<u32> for u16 {}

impl Narrow for u16 {}

impl<T> Lends<T> for u16 {}
