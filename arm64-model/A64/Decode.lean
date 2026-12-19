-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0
module

public import A64.Insn

public section

namespace A64

/-! Decoding: bits to `Instr`.

The field layouts were derived from the A64 encoding space and reconciled
against the anchor words of issue #7; every anchor is asserted in
`test/A64Test/Anchors.lean`, and the forms in scope also match what
llvm-mc assembles. Fixed fields are checked, so words outside this cut's
scope decode to `none` rather than to a wrong instruction. -/

/-- Build a `Fin bound` from a `Nat`, or `none` when out of range. -/
def mkFin (n bound : Nat) : Option (Fin bound) :=
  if h : n < bound then some ⟨n, h⟩ else none

/-- Bits `hi` down to `lo` of a 32-bit word's value, as a `Nat`. -/
def field (x : Nat) (hi lo : Nat) : Nat :=
  (x >>> lo) &&& ((1 <<< (hi - lo + 1)) - 1)

/-- Decode one 32-bit instruction word. `none` means "not in this cut's
scope": a 32-bit variant, a flag-setting variant, a shifted or extended
register form beyond LSL, or an encoding this model does not cover. -/
def decode (w : BitVec 32) : Option Instr :=
  let x := w.toNat
  let f := field x
  let top6 := f 31 26
  -- Unconditional branch, immediate: 000101 is B, 100101 is BL.
  if top6 == 0b000101 then some (.b (f 25 0))
  else if top6 == 0b100101 then some (.bl (f 25 0))
  -- Data processing, immediate: ADD/SUB, 64-bit, no flags, no shift.
  -- The op bit [30] sits inside top6, so the group is matched on sf, S
  -- and the fixed bits, and op picks ADD or SUB below.
  else if f 31 31 == 1 && f 29 29 == 0 && f 28 24 == 0b10001 && f 23 22 == 0 then
    match mkFin (f 4 0) 32, mkFin (f 9 5) 32 with
    | some rd, some rn =>
      some (if f 30 30 == 0 then .addImm rd rn (f 21 10) else .subImm rd rn (f 21 10))
    | _, _ => none
  -- Data processing, register: ADD/SUB, 64-bit, no flags, LSL only.
  -- As above, op is matched below rather than in the group test. Bit
  -- [21] = 0 tells the shifted form from the extended-register form.
  else if f 31 31 == 1 && f 29 29 == 0 && f 28 24 == 0b01011
      && f 23 22 == 0 && f 21 21 == 0 then
    match mkFin (f 4 0) 32, mkFin (f 9 5) 32, mkFin (f 20 16) 32 with
    | some rd, some rn, some rm =>
      some (if f 30 30 == 0 then .addReg rd rn rm (f 15 10) else .subReg rd rn rm (f 15 10))
    | _, _, _ => none
  -- Wide immediate: MOVZ (opc = 10), MOVK (opc = 11), 64-bit.
  else if f 31 31 == 1 && f 28 23 == 0b100101 then
    match mkFin (f 4 0) 32, mkFin (f 22 21) 4 with
    | some rd, some hw =>
      if f 30 29 == 0b10 then some (.movZ rd (f 20 5) hw)
      else if f 30 29 == 0b11 then some (.movK rd (f 20 5) hw)
      else none
    | _, _ => none
  -- Load and store, 64-bit, unsigned immediate offset: size = 11,
  -- fixed 111001, opc 01 is LDR and 00 is STR.
  else if top6 == 0b111110 && f 29 24 == 0b111001 then
    match mkFin (f 4 0) 32, mkFin (f 9 5) 32 with
    | some rt, some rn =>
      if f 23 22 == 0b01 then some (.ldr rt rn (f 21 10))
      else if f 23 22 == 0b00 then some (.str rt rn (f 21 10))
      else none
    | _, _ => none
  -- Return: 1101011001011111 in bits 31..16, zero fields elsewhere.
  else if f 31 16 == 0xD65F && f 15 10 == 0 && f 4 0 == 0 then
    match mkFin (f 9 5) 32 with
    | some rn => some (.ret rn)
    | none => none
  else none

end A64

end -- public section
