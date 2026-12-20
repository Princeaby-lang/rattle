# Rattle Programming Language — Beginner-Friendly Step-by-Step Guide

> A simple, visual guide to learning **Anthropic's Rattle** programming language and the **AnTT** proof assistant — written for developers who want to understand Rattle quickly without getting lost in dense research docs.

[![Official Repo](https://img.shields.io/badge/Official%20Repo-anthropics%2Frattle-181717?logo=github)](https://github.com/anthropics/rattle)
[![Target](https://img.shields.io/badge/Target-x86--64%20Linux-blue)](#3-setup-and-system-requirements)
[![Status](https://img.shields.io/badge/Status-Research%20Preview-orange)](#disclaimer)

---

## Disclaimer

This is an unofficial, community-friendly learning guide based on the official [`anthropics/rattle`](https://github.com/anthropics/rattle) repository. Rattle is a **research preview** and is not security-audited for production use.

---

## Table of Contents

1. [What is Rattle?](#1-what-is-rattle)
2. [How Rattle Works (Diagram)](#2-how-rattle-works-diagram)
3. [Setup and System Requirements](#3-setup-and-system-requirements)
4. [Anatomy of a Rattle Crate](#4-anatomy-of-a-rattle-crate)
5. [Your Learning Roadmap (Step-by-Step)](#5-your-learning-roadmap-step-by-step)
6. [Step 1: Start Without Proofs (Rust Dialect)](#6-step-1-start-without-proofs-rust-dialect)
7. [Step 2: Write Your First Contract](#7-step-2-write-your-first-contract)
8. [Step 3: Understand References (`.now`, `.old`, `.new`)](#8-step-3-understand-references-now-old-new)
9. [Step 4: Types, Invariants, and Models](#9-step-4-types-invariants-and-models)
10. [Step 5: Operators That Require Proofs](#10-step-5-operators-that-require-proofs)
11. [Step 6: Linear Types, `Drop`, and `Copy`](#11-step-6-linear-types-drop-and-copy)
12. [Step 7: AnTT Essentials for Beginners](#12-step-7-antt-essentials-for-beginners)
13. [Step 8: Loops, Invariants, and Termination Measures](#13-step-8-loops-invariants-and-termination-measures)
14. [Step 9: Proofs and Tactics Made Simple](#14-step-9-proofs-and-tactics-made-simple)
15. [Step 10: Advanced Features Overview](#15-step-10-advanced-features-overview)
16. [How to Practice Using This Repo](#16-how-to-practice-using-this-repo)
17. [Commands Cheatsheet](#17-commands-cheatsheet)
18. [Current Limitations](#18-current-limitations)
19. [Official Resources & Best Examples](#19-official-resources--best-examples)

---

## 1. What is Rattle?

**Rattle** is a **Rust-like, dependently-typed, formally verified systems programming language** released by Anthropic.

In simple words:
- It **looks and feels like Rust** (ownership, borrowing, structs, enums, traits, generics, pattern matching, `async`).
- Instead of silently crashing or having hidden bugs, Rattle lets you **mathematically prove** that your program is safe and behaves exactly the way you promised.
- Contracts and proofs are written in **AnTT**, a proof assistant similar to Agda or Lean.

### The 3 Goals of Rattle

| Goal | What it means for you |
|---|---|
| **Correctness** | Prove safety and functional correctness end-to-end — from source code down to the final executable bytes. |
| **Fast Compilation** | Designed for much faster debug builds than Rust and quick incremental rebuilds. |
| **Fast Binaries** | Low-level systems performance (OS kernels, runtimes, compression, ray tracing) with a verified optimizing backend. |

---

## 2. How Rattle Works (Diagram)

Here is the simplest mental model of how a Rattle program goes from source code to a verified executable:

```mermaid
flowchart TD
    A["Rattle Source Code (src/*.rt)\n+ Contracts (requires / ensures)"] --> B["Compiler Frontend\n(Rust-like syntax -> MIR)"]
    S["Specifications (specs/Lib.antt)\nMath definitions in AnTT"] --> C["Proof Obligations (Goals)"]
    B --> C
    P["Proofs & Invariants (proofs/*.antt)\nTactics: auto, grind, omega"] --> D["AnTT Proof Checker"]
    C --> D
    D -->|"All goals proved"| E["Verified Backend\n(MIR -> x86-64 Linux)"]
    D -->|"Open goal remains"| F["Compiler Shows Exact Goal\nYou refine invariant / proof"]
    F --> P
    E --> G["Verified Executable Binary"]
```

### The Three Layers of Verification

```mermaid
flowchart LR
    L1["1. Your Code (.rt)\nWhat runs on the CPU"] --> L2["2. Your Spec (.antt)\nWhat the code MUST do"]
    L2 --> L3["3. Your Proof (.antt)\nWhy the code ALWAYS obeys the spec"]
```

> **Key idea:** Contracts (`requires` / `ensures`) and `specs/` **never run at runtime**. They exist only during compilation so AnTT can verify your code.

---

## 3. Setup and System Requirements

Before trying to compile real Rattle binaries, check the official requirements:

| Requirement | Official Support |
|---|---|
| **OS / CPU** | **x86-64 Linux** with AVX2 support |
| **Memory** | **16 GiB RAM** to build programs, **32 GiB RAM** to bootstrap the compiler |
| **Disk** | ~10 GB (up to ~100 GB for the full test suite) |
| **Tools** | `gcc`, **Bazelisk** (installed as `bazel`), `rustup`, Bash 4.4+, GNU coreutils 8.31+ |
| **Bootstrap time** | **4–6 hours** on 12 cores |

> **On macOS, Windows, or ARM64?** You cannot bootstrap the Rattle compiler natively on those platforms yet. Use an **x86-64 Linux VM, cloud instance, or WSL2 (x86-64)** to run builds, and use this repo's `starter-crate/` to learn and practice reading/writing Rattle code right away.

### Setting up on x86-64 Linux

```sh
# 1. Clone the official Rattle repository
git clone https://github.com/anthropics/rattle.git
cd rattle/rattle

# 2. Add the musl target for AnTT
(cd ../antt && rustup target add x86_64-unknown-linux-musl)

# 3. Bootstrap the compiler (takes 4-6 hours on 12 cores)
./bootstrap.sh

# 4. Run a verified demo program
echo hello | bazel run //tests/programs/cat
```

---

## 4. Anatomy of a Rattle Crate

Every Rattle project separates **code**, **specifications**, and **proofs** into clean folders:

```text
starter-crate/
├── BUILD.bazel          # Tells Bazel how to build and verify this crate
├── src/
│   ├── main.rt          # Executable entry point (or lib.rt for a library)
│   └── lib.rt           # Code + contracts (requires / ensures)
├── specs/
│   └── Lib.antt         # Mathematical helper definitions used in contracts
└── proofs/
    ├── Invariants.antt  # Loop invariants and termination measures
    └── Lib.antt         # Tactics and manual proofs
```

To understand what any Rattle crate **promises**, you only need to read:
1. The contracts in `src/`
2. The definitions in `specs/`
3. `BUILD.bazel`

You do **not** have to manually trust `proofs/` — AnTT checks them automatically.

### Minimal `BUILD.bazel`

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "my_app",
    deps = ["@rattle//library/std"],
)
```

---

## 5. Your Learning Roadmap (Step-by-Step)

Do **not** jump straight into raw pointers, SIMD, or separation logic. Follow this order:

```mermaid
flowchart LR
    S1["1. Rust Dialect\n(No proofs)"] --> S2["2. Contracts\n(requires/ensures)"]
    S2 --> S3["3. Specs\n(specs/Lib.antt)"]
    S3 --> S4["4. Loops\n(Invariants & measures)"]
    S4 --> S5["5. Data Types\n(ghost fields & Model)"]
    S5 --> S6["6. Tactics & Proofs\n(auto, grind, omega)"]
```

A great practice loop when you have the compiler running:
1. Write a tiny function with a contract.
2. Run `bazel run //PACKAGE:NAME.dev -- --only your_fn`.
3. Read the open goal the compiler prints.
4. Strengthen your invariant or add a tactic/lemma.
5. Repeat until `bazel build` exits with `0`.

---

## 6. Step 1: Start Without Proofs (Rust Dialect)

If you are brand new, start with `#![dialect(Rust)]` at the top of a `.rt` file (or use a `.rs` file).

```rattle
#![dialect(Rust)]

fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}

fn main() {
    println!("{}", normalize("Hello, Rattle!"));
}
```

In the Rust dialect:
- Integer overflow and out-of-bounds indexing **panic** (no proof needed).
- Floats are allowed to be `NaN`.
- Every type you declare can be dropped automatically.
- Rattle proves **memory safety** without forcing you to write contracts yet.

---

## 7. Step 2: Write Your First Contract

In plain Rattle, functions can declare what they **assume** (`requires`) and what they **guarantee** (`ensures`).

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

And in `specs/Lib.antt`:

```antt
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

Read that line in plain terms:
- `#[total]` — this function never panics and always terminates.
- `result ≡ specs.larger x y` — the return value equals `larger(x, y)`.
- Notice AnTT calls functions **without parentheses**: `specs.larger x y`.

### Common Contract Attributes & Clauses

| Syntax | Meaning |
|---|---|
| *(nothing)* | Memory safe and no own IO, but may panic or loop forever. |
| `requires { P }` | Every caller must prove `P`. Nothing checks it at runtime. |
| `ensures { Q }` | `Q` is guaranteed to hold whenever the function returns. |
| `#[never_panics]` | Function will never panic. |
| `#[total]` | Never panics **and** always terminates (cannot do blocking IO). |
| `#[unconfined]` | Allowed to exit or perform IO (e.g., `println!`). |
| `#[partial]` | Opts a function out of a crate-wide `#![total]`. |
| `total_if { P }` | Terminates whenever `P` holds. |
| `panics_only_if { P }` | Can only panic if `P` holds (`⊥` means never panics). |
| `ghost x: { T }` | Proof-only parameter that does not exist at runtime. |

Crate-level attributes: `#![targets("x86_64-linux")]`, `#![total]`, `#![never_panics]`.

---

## 8. Step 3: Understand References (`.now`, `.old`, `.new`)

Because contracts talk about mathematical values rather than memory addresses, references have special fields:

| Reference | Syntax in Contract | Meaning |
|---|---|---|
| `x: &T` (immutable borrow) | `x.now` | The value `x` currently points to |
| `x: &mut T` (mutable borrow) | `x.old` | The value before the call |
| `x: &mut T` (mutable borrow) | `x.new` | The value when the borrow ends |

Example (`Vec::push`):

```rattle
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }
```

This says: *"after `push`, the vector is the old vector with `value` appended at the end."*

---

## 9. Step 4: Types, Invariants, and Models

You can attach rules directly to your structs using a **`ghost` field** (an invariant that always holds) and **`impl Model`** (how contracts view your type).

```rattle
use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    #[total]
    pub fn new() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }
}
```

- `ghost even` has **zero runtime cost**. Every constructor/mutator must prove `n % 2 ≡ 0`, and every user can assume it.
- `impl Model` tells contracts to treat an `Even` as a simple natural number `ℕ`, so `new()` can simply state `result ≡ 0`.

Traits can also define `ghost` members and contracts that every implementation must obey.

---

## 10. Step 5: Operators That Require Proofs

In plain Rattle, there are **no silent runtime checks** for overflow or out-of-bounds indexing. Each operator creates a proof obligation:

| You write | You must prove |
|---|---|
| `a + b`, `a - b`, `a * b`, `-a` | No integer overflow |
| `a / b`, `a % b` | `b ≠ 0` and quotient does not overflow |
| `a << n`, `a >> n` | `n` is within valid bit range |
| `a[i]` | `i` is in bounds |
| `&a[i..j]` | Range is in bounds (and on char boundaries for `&str`) |
| `n as u8` | Value fits in `u8` |
| `f32` / `f64` math | Result is not `NaN` |

If you intentionally want wrapping math, use explicit methods like `wrapping_add`.

---

## 11. Step 6: Linear Types, `Drop`, and `Copy`

Every type in Rattle falls into one of three categories:

```mermaid
flowchart TD
    T["Rattle Type"] --> L["Linear (default)\nMust be consumed exactly once"]
    T --> D["Drop (affine)\nCan go out of scope; runs destructor"]
    T --> C["Copy\nCan be duplicated freely with memcpy"]
```

- **Linear** is the default. Letting a linear value go out of scope without consuming it is a compile error.
- Add `#[derive(Drop)]` to get normal Rust-like drop behavior.
- In generic code, if you drop a value of type `T`, you must write `T: Drop`.

---

## 12. Step 7: AnTT Essentials for Beginners

AnTT is the small language used inside `requires { ... }`, `ensures { ... }`, `specs/`, and `proofs/`.

### How Rattle Values Appear in AnTT

| Rattle Code | AnTT View |
|---|---|
| `u8`, `u16`, `u32`, `u64`, `usize` | `ℕ` (natural number; `-` saturates at `0`) |
| `i32`, `i64` | `ℤ` (uses `<ℤ`, `+ℤ`, `-ℤ`, `*ℤ`, `pos 5`) |
| `bool` | `Bool` (write `b ≡ true` or `b ≡ false`) |
| `Vec<T>`, `[T; N]`, `&[T]` | `List T` (`length xs.now`, `get_elem? xs i`) |
| `&str`, `String`, `char` | List of bytes, and `ℕ` |
| `(A, B, C)` | Flat tuple (`.0`, `.1`, `.2`) |
| `Box<T>` | Just `T` |
| `f(a, b)` | `f a b` (no parentheses or commas) |

### Logic Symbols You Will See Everywhere

| Symbol | Meaning |
|---|---|
| `≡` / `≢` | Equals / Not equals |
| `×` | Logical AND (and product/tuple type) |
| `⊎` | Logical OR |
| `→` | Implies (and function arrow) |
| `¬` | Not |
| `⊤` / `⊥` | True / False |
| `λ x. ...` | Lambda (closure) |

### 3 Beginner Mistakes to Avoid in AnTT
1. **Always put spaces around operators and inside list brackets:** write `a + b` and `[ x ]`, NOT `a+b` or `[x]`.
2. **Definitions are opaque by default:** use `abbrev` in `specs/Lib.antt` so tactics can see inside them.
3. **Never guess field names:** use `?` as a hole and let the compiler print the exact goal and available facts.

---

## 13. Step 8: Loops, Invariants, and Termination Measures

Loops forget facts unless you tell the prover what stays true on every iteration. That rule is called a **loop invariant**, and it lives in `proofs/Invariants.antt`.

```rattle
#[total]
pub fn find(items: &[u32], key: u32) -> Option<usize>
    ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
    ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
{
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}
```

In `proofs/Invariants.antt`:

```antt
abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
```

- `loop-i` is named after the first variable in the loop condition (or the loop's label like `'scan: while`).
- `loop-i-measure` is required for `while`/`loop` in `#[total]` code — it is a number that strictly decreases every iteration.
- For `for x in items` loops, `now.x-iterator` is the remaining list of elements.

---

## 14. Step 9: Proofs and Tactics Made Simple

Start every `proofs/Lib.antt` with a default tactic so routine goals close automatically:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

### Quick Tactic Guide

| Tactic | Use it when |
|---|---|
| `refl` | Both sides are already identical |
| `omega` | Linear arithmetic (`+`, `-`, `<`, `≤`, `=`) on `ℕ` |
| `grind` | Arithmetic + equations + simple case splits |
| `grind_qf` | Branching on `Bool`, `Option`, or enums |
| `cc` | Equality chains and constructor distinctness |
| `rw (a, b) t` | Rewrite once using lemmas |
| `simp (a, b) t` | Rewrite repeatedly until simplified |
| `auto` | Rattle's built-in general default tactic |

When several goals need the same intermediate fact, state it once inside your Rattle function body:

```rattle
let (left, right) = (a / 2, b / 2);
prove! { left + right < 256 };
left + right
```

---

## 15. Step 10: Advanced Features Overview

Once you are comfortable with basics, Rattle also supports:

- **Deadlock-free threads:** `Mutex<T, Leveled>` assigns each lock a numeric level and verifies locks are acquired in decreasing order.
- **Pinning & `async`:** Built-in `&pin mut T` and `PinBox<T>`, with contracts on `async fn` and `async` blocks.
- **SIMD:** `Simd<T, N>` (power-of-two lanes up to 64), modeled as lists of lanes in contracts.
- **Verified `unsafe` code:** Raw pointers are verified using separation logic proofs.
- **Verified inline assembly:** `asm fn` verifies x86 machine code against its contract.
- **Trait laws & named impls:** Handwritten `PartialEq`/`Ord` prove algebraic laws; multiple named impls per type are supported.
- **Abort on panic:** No unwinding — panics abort with `SIGILL` and stack overflows abort with `SIGTRAP`.

---

## 16. How to Practice Using This Repo

This repo includes a minimal starter layout in [`starter-crate/`](starter-crate/):

- [`starter-crate/BUILD.bazel`](starter-crate/BUILD.bazel) — Bazel build rule
- [`starter-crate/src/main.rt`](starter-crate/src/main.rt) — Rust-dialect starter file (edit and experiment freely)
- [`starter-crate/src/lib.rt`](starter-crate/src/lib.rt) — Plain Rattle starter with `requires`/`ensures`
- [`starter-crate/specs/Lib.antt`](starter-crate/specs/Lib.antt) — Starter AnTT spec file
- [`starter-crate/proofs/Lib.antt`](starter-crate/proofs/Lib.antt) — Starter proof file with `default_tactic`
- [`starter-crate/proofs/Invariants.antt`](starter-crate/proofs/Invariants.antt) — Starter loop invariants file

Ready to try hands-on challenges? Open [**PRACTICE_EXERCISES.md**](PRACTICE_EXERCISES.md) for 5 progressive exercises!

---

## 17. Commands Cheatsheet

Run these on an x86-64 Linux machine with the bootstrapped Rattle compiler:

```sh
# Fast incremental proof checking while learning
bazel run //PACKAGE:NAME.dev
bazel run //PACKAGE:NAME.dev -- --only my_function

# Full verified build
bazel build //PACKAGE:NAME

# Build and run a verified binary
bazel run //PACKAGE:NAME

# Run #[test] functions
bazel test //PACKAGE:NAME_test

# Check a standalone AnTT file (while working)
antt check --allow-holes src/Foo.antt

# Final strict AnTT check (no holes allowed)
antt check src
```

---

## 18. Current Limitations

- Only **x86-64 Linux** is supported right now (no native macOS, Windows, or ARM64 compiler yet).
- Missing Rust features include `static mut`, `union`, `repr(packed)`, `repr(C)` on enums, `asm!`, `include_bytes!`, proc macros, build scripts, and a package manager.
- Standard library is still incomplete (no process spawning, `mmap`, or `io_uring`).
- Foreign C calls (FFI) take their declared contract as an axiom rather than proving it.
- Stack/heap overflow abort-freedom is not yet ruled out by general contracts.
- Debug info has function names but no line numbers or unwind tables yet.

---

## 19. Official Resources & Best Examples

From [`anthropics/rattle`](https://github.com/anthropics/rattle):

- **Official Rattle Guide:** `rattle/docs/GUIDE.md`
- **Official Rattle Reference:** `rattle/docs/REFERENCE.md`
- **Handwritten Proofs (Separation Logic):** `rattle/docs/BY_HAND.md`
- **Threat Model:** `rattle/docs/THREAT_MODEL.md`
- **AnTT Primer:** `antt/docs/primer.md`
- **Beginner Rust-dialect programs:** `rattle/tests/first_programs/`
- **Smallest verified crate:** `rattle/tests/programs/separate/a/`
- **Verified `cat` (IO contracts):** `rattle/tests/programs/cat/`
- **Verified `Vec`:** `rattle/tests/programs/vec/`
- **Flagship demos:** `rattle/examples/exprc/` (verified compiler), `rattle/examples/zlib/` (verified compression), `rattle/examples/ray_tracer/` (verified ray tracer)

---

## License

This guide is released under the [Apache License 2.0](LICENSE).
