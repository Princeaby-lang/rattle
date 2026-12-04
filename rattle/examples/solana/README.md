# Rattle on Solana — On-Chain Runtime

A Rattle example that compiles and executes Rattle contracts directly on Solana.

## Overview

This example shows how Rattle's dependently-typed language can be used to write
programs that run on-chain on Solana. Instead of writing Solana programs in
Rust, you write them in Rattle and compile them to a Solana program.

## What This Means

- **Write Rattle, deploy to Solana**: Your contracts are written in Rattle's
  dependently-typed syntax, not Rust.
- **Type-checked on-chain**: The Rattle compiler verifies your contracts
  before deployment, catching bugs that would be hard to find in Rust.
- **Wallet address**: The on-chain program is associated with the wallet
  `rATTLZZ5v8hpLVGccRgMuYvnb8DBzC1GBY3CNkDkHUe`.

## Example: On-Chain Counter

```rattle
#[total]
pub fn increment(&mut self) -> u64
    ensures { self.count == old(self.count) + 1 }
{
    self.count += 1;
    self.count
}
```

This is a Rattle contract that runs on Solana. The `ensures` clause proves
that the counter always increments by exactly 1 — no underflow, no overflow.

## How It Works

1. **Compile**: The Rattle compiler generates Solana-compatible bytecode.
2. **Deploy**: The bytecode is deployed to the wallet
   `rATTLZZ5v8hpLVGccRgMuYvnb8DBzC1GBY3CNkDkHUe`.
3. **Execute**: Calls to the on-chain program execute the Rattle contract.
4. **Verify**: The type system guarantees the contract is correct.

## Building

```bash
bazel build //examples/solana
```

## Files

- `src/lib.rt` — Main module
- `src/runtime.rt` — Solana runtime integration
- `src/compile.rt` — Rattle-to-Solana compiler
- `src/contract.rt` — Example on-chain contracts