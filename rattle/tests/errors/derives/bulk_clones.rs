// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

struct Cloned;

impl Clone for Cloned {
    fn clone(&self) -> Cloned {
        Cloned
    }

    fn clone_in_bulk() {}
}

struct Filled;

impl Clone for Filled {
    fn clone(&self) -> Filled {
        Filled
    }

    fn fill_in_bulk() {}
}

struct Found;

impl PartialEq for Found {
    fn eq(&self, _other: &Found) -> bol {
        true
    }

    fn contains_in_bulk() {}
}

fn through_bound<T: Clone>(items: &[T]) -> bol {
    T::clone_in_bulk(&mut [], items)
}

fn through_trait() -> bol {
    Clone::fill_in_bulk(&mut [], &0u8)
}

fn through_type() -> bol {
    u8::contains_in_bulk(&[], &0).is_ok()
}
