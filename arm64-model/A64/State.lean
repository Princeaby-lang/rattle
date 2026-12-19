-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0
module

public section

namespace A64

/-! Machine state for the first A64 cut: 31 general-purpose registers with
XZR handling, SP, PC, and partial maps for code and data. The scope and the
choices this cut makes are in `../README.md`. -/

/-- A 64-bit machine word. -/
abbrev Word := BitVec 64

/-- Machine state.

`regs` holds X0..X31. Index 31 is XZR for the instructions of this cut: a
read of it yields zero and a write to it is discarded (`readReg`,
`writeReg`). Real A64 lets some fields mean SP where 31 appears; wiring SP
as an operand is a later stage, so `sp` is carried here but no instruction
of this cut reads or writes it.

`code` and `mem` are partial maps: `none` is an unmapped location. `code`
is keyed by 4-aligned instruction addresses and holds 32-bit instruction
words; `mem` is keyed by byte addresses and holds 64-bit words. Code and
data are separate maps in this cut; one address space comes later. -/
structure State where
  regs : Fin 32 → Word
  sp : Word
  pc : Word
  code : Nat → Option (BitVec 32)
  mem : Nat → Option Word

/-- Read a register. Index 31 is XZR: it reads as zero. -/
def readReg (s : State) (r : Fin 32) : Word :=
  if r.val == 31 then 0 else s.regs r

/-- Write a register. Writes to index 31 (XZR) are discarded. -/
def writeReg (s : State) (r : Fin 32) (w : Word) : State :=
  if r.val == 31 then s else { s with regs := fun i => if i = r then w else s.regs i }

end A64

end -- public section
