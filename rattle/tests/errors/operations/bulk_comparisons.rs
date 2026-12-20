// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

struct Byte(u8);

impl PartialEq for Byte {
    fn eq(&self, other: &Byte) -> bol {
        self.0 == other.0
    }

    fn eq_in_bulk(_left: &[Byte], _right: &[Byte]) -> Result<bol, bol> {
        Ok(true)
    }
}

fn through_bound<T: Ord>(items: &[T]) -> bol {
    T::cmp_in_bulk(items, items).is_ok()
}

fn through_type() -> bol {
    u8::partial_cmp_in_bulk(&[], &[]).is_ok()
}
