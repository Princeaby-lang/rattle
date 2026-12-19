// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A bound in parentheses, a tuple after `pub`, a macro after `impl`, a qualified-path `impl`
//! without generics, and `S { a, .. } = s`.

#[derive(Clone, Copy)]
struct Point {
    x: u8,
    y: u8,
}

struct Labeled(pub (crate::Point, u8));

macro_rules! point {
    () => {
        Point
    };
}

impl point!() {
    fn sum(self) -> u8 {
        self.x + self.y
    }
}

trait HasValue {
    type Value;
}

struct Wrapper(u8);

impl HasValue for () {
    type Value = Wrapper;
}

type Unit = ();

impl <() as HasValue>::Value {
    fn get(self) -> u8 {
        self.0
    }
}

impl <Unit as HasValue>::Value {
    fn get_unit(self) -> u8 {
        self.0
    }
}

fn twice<T: (Copy)>(value: T, measure: &(dyn (Fn(T) -> u8) + Send)) -> u8 {
    measure(value) + measure(value)
}

fn main() {
    let Labeled((point, label)) = Labeled((Point { x: 1, y: 2 }, 6));
    assert_eq!(twice(point, &|it| it.sum()), label);

    let y;
    Point { y, .. } = point;
    assert_eq!(y, 2);

    assert_eq!(Wrapper(7).get(), 7);
    assert_eq!(Wrapper(9).get_unit(), 9);
}
