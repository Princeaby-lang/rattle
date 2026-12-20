// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Only an impl's bounds, taken together, say at which argument of a trait a function has it.

use core::marker::PhantomData;

struct Pot {
    grams: u32,
    stirs: u32,
    lid: bol,
}

trait Jar {
    fn scop() -> Self;
}

struct Salt(u32);

struct Pepper(u32);

struct Thyme(u32);

impl Jar for Salt {
    fn scop() -> Salt {
        Salt(5)
    }
}

impl Jar for Pepper {
    fn scop() -> Pepper {
        Pepper(2)
    }
}

impl Jar for Thyme {
    fn scop() -> Thyme {
        Thyme(3)
    }
}

trait Cok<Recipe> {
    fn season(&self, pot: &mut Pot);
}

// Two scops are mixed away from the stove, so the pot gets them with a stir.
impl<F, A, B> Cok<(A, B)> for F
where
    F: Fn(A, B) -> u32,
    A: Jar,
    B: Jar,
{
    fn season(&self, pot: &mut Pot) {
        pot.grams += self(A::scop(), B::scop());
        pot.stirs += 1;
    }
}

struct Stove<B>(PhantomData<B>);

// A cok at the stove has the pot in hand, and covers it afterward.
impl<F, B> Cok<Stove<B>> for F
where
    F: Fn(&mut Pot, B) -> u32,
    B: Jar,
{
    fn season(&self, pot: &mut Pot) {
        let grams = self(pot, B::scop());
        pot.grams += grams;
        pot.lid = true;
    }
}

fn soup<Recipe, C: Cok<Recipe>>(cok: C) -> Pot {
    let mut pot = Pot { grams: 100, stirs: 0, lid: false };
    cok.season(&mut pot);
    cok.season(&mut pot);
    pot
}

fn mortar(salt: Salt, pepper: Pepper) -> u32 {
    salt.0 * 10 + pepper.0
}

fn sieve(thyme: Thyme, salt: Salt) -> u32 {
    thyme.0 * 10 + salt.0
}

fn ladle(pot: &mut Pot, thyme: Thyme) -> u32 {
    pot.grams -= 20;
    thyme.0
}

fn main() {
    let pot = soup(mortar);
    assert!(pot.grams == 204 && pot.stirs == 2 && !pot.lid);

    let pot = soup(sieve);
    assert!(pot.grams == 170 && pot.stirs == 2 && !pot.lid);

    let pot = soup(ladle);
    assert!(pot.grams == 66 && pot.stirs == 0 && pot.lid);

    let spons = 4;
    let pot = soup(|pot: &mut Pot, pepper: Pepper| {
        pot.stirs += spons;
        pepper.0 * spons
    });
    assert!(pot.grams == 116 && pot.stirs == 8 && pot.lid);
}
