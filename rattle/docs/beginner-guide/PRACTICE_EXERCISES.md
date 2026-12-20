# Rattle Practice Exercises (Beginner to Intermediate)

Work through these exercises in order using [`starter-crate/`](starter-crate/). Start simple, then gradually add contracts, specs, invariants, and proofs.

---

## Level 1 — Rust Dialect Warmup (No Proofs)

Open [`starter-crate/src/main.rt`](starter-crate/src/main.rt) and write:

1. A function `greet(name: &str) -> String` that trims whitespace and greets the user.
2. A function `sum_even(nums: &[u32]) -> u32` that adds only even numbers.

**Goal:** Get comfortable with `.rt` files and `#![dialect(Rust)]`.

---

## Level 2 — Your First Verified Contract

In [`starter-crate/src/lib.rt`](starter-crate/src/lib.rt), write a `min` function with a contract:

```rattle
#[total]
pub fn min(x: u8, y: u8) -> u8
    ensures { result ≡ specs.smaller x y }
{
    if x < y { x } else { y }
}
```

Then add `smaller` to [`starter-crate/specs/Lib.antt`](starter-crate/specs/Lib.antt):

```antt
abbrev pub smaller : ℕ → ℕ → ℕ
smaller x y = cond (ltb x y) x y
```

**Goal:** Understand how `src/lib.rt` connects to `specs/Lib.antt`.

---

## Level 3 — Preconditions (`requires`) to Prevent Overflow

Write a `double_u8` function that doubles a `u8` without overflowing:

```rattle
#[total]
pub fn double_u8(x: u8) -> u8
    requires { x < 128 }
    ensures { result ≡ x + x }
{
    x + x
}
```

**Challenge:** Try removing `requires { x < 128 }`. On an x86-64 Linux setup with the Rattle compiler, observe the overflow proof obligation it reports!

---

## Level 4 — Struct Invariant (`ghost` field) and `Model`

Create a `Percentage` struct that can **never** hold a value greater than `100`:

```rattle
use std::marker::Model;

#[derive(Drop)]
pub struct Percentage {
    value: u8,
    ghost valid: { value ≤ 100 },
}

impl Model for Percentage {
    ghost Value = { ℕ };
    ghost Percentage = { λ value. value };
}

impl Percentage {
    #[total]
    pub fn new(value: u8) -> Percentage
        requires { value ≤ 100 }
        ensures { result ≡ value }
    {
        Percentage { value }
    }
}
```

**Challenge:** Add a `remaining(&self) -> u8` method with `ensures { result ≡ 100 - self.now }`.

---

## Level 5 — Loop Invariant & Termination Measure

Write a `contains` function that checks if a slice contains a target value:

```rattle
#[total]
pub fn contains(items: &[u32], key: u32) -> bool {
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return true;
        }
        i += 1;
    }
    false
}
```

Then write its invariant and measure in [`starter-crate/proofs/Invariants.antt`](starter-crate/proofs/Invariants.antt):
- `loop-i`: for every index `j < now.i`, `items[j] ≢ key`.
- `loop-i-measure`: `length now.items - now.i`.

**Goal:** Learn how Rattle proves that loops stay in bounds and always terminate.
