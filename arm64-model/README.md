# An A64 (AArch64) integer model, started

The first cut of the AArch64 model for the Open Rattle roadmap: stage S2 of
epic #1, [issue #7](https://github.com/openrattleorg/rattle/issues/7). It is a
standalone Lean 4 package in the style of `x86-model/x86/lean`, with no
dependencies beyond Lean core.

## Scope

64-bit A64, user mode. Decode, encode and execute for:

- `ADD`/`SUB`, immediate and register variants (the register variant takes
  an LSL shift amount only)
- `MOVZ`/`MOVK`
- `LDR`/`STR`, immediate unsigned offset (scaled by 8)
- `B`, `BL`, `RET`

State: 31 general-purpose registers (index 31 is XZR: reads yield zero,
writes are discarded), SP (carried, but no instruction of this cut reads or
writes it), PC, and two partial maps: `code`, keyed by 4-aligned instruction
addresses, and `mem`, keyed by byte addresses. `step` yields `none` on a
fetch miss or an undecodable word; no faults are modelled. An LDR from an
unmapped address reads as zero.

Deliberately out of scope for this cut: 32-bit variants, flag-setting
variants (no NZCV), shifted or extended register forms beyond LSL, SP as an
operand (real A64 lets some fields mean SP where 31 appears; this cut reads
31 as XZR everywhere), the system and SIMD instruction spaces, and faults.

## Encodings

The field layouts were derived from the A64 encoding space and reconciled
against the anchor words of issue #7; every anchor is asserted in
`test/A64Test/Anchors.lean`. The forms in scope also match instructions
assembled with llvm-mc (LLVM, Apache 2.0 WITH LLVM-exception), used only as
an oracle. No specification text is copied.

## Building and testing

With elan and the pinned toolchain:

    lake build

The tests are Lean theorems — the anchors, encode/decode round-trips for
every form, and execution sequences with hand-computed results — checked
when `A64Test` builds, in the style of x86-model's example library.

## Co-simulation

Not done yet: nothing here has been run against real ARM64 hardware or
Sail-arm. That is the next step for issue #7 (real ARM64 hardware, or the
free ubuntu-24.04-arm CI runners once a maintainer adds a workflow).
