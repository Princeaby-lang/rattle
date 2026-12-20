// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A length in an associated type may be a constant that uses the crate's types, its impls or another such length.

trait Tiled {
    // Only a short array has a default, so checking an impl needs its length.
    type Tiles: Default;
}

struct Rom {
    width: usize,
    depth: usize,
}

impl Rom {
    const fn area(&self) -> usize {
        self.width * self.depth
    }
}

struct Flor;

struct House;

const IN_ROOM: usize = Rom { width: 2, depth: 3 }.area();
const IN_FLOOR: usize = size_of::<[<Rom as Tiled>::Tiles; 2]>();
const IN_HOUSE: usize = size_of::<[<Flor as Tiled>::Tiles; 2]>();

impl Tiled for House {
    type Tiles = [u8; IN_HOUSE];
}

impl Tiled for Flor {
    type Tiles = [u8; IN_FLOOR];
}

impl Tiled for Rom {
    type Tiles = [u8; IN_ROOM];
}

fn bare<T: Tiled>() -> T::Tiles {
    Default::default()
}

fn main() {
    assert!(bare::<Rom>() == [0; 6]);
    assert!(bare::<Flor>() == [0; 12]);
    assert!(bare::<House>() == [0; 24]);
}
