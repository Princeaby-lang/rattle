-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0
module

public import A64.Insn

public section

namespace A64

/-! Encoding: `Instr` to bits.

Each base word carries its group's fixed bits, verified against the anchor
words of issue #7. Immediates and register numbers are masked into place,
so `encode` is total: out-of-range constructor values are masked rather
than rejected. It is meant for well-formed instructions, the ones `decode`
produces. -/

/-- Encode one instruction. -/
def encode (i : Instr) : BitVec 32 :=
  match i with
  | .addImm rd rn imm =>
    BitVec.ofNat 32 (0x91000000 ||| ((imm &&& 0xFFF) <<< 10) ||| (rn.val <<< 5) ||| rd.val)
  | .subImm rd rn imm =>
    BitVec.ofNat 32 (0xD1000000 ||| ((imm &&& 0xFFF) <<< 10) ||| (rn.val <<< 5) ||| rd.val)
  | .addReg rd rn rm amt =>
    BitVec.ofNat 32 (0x8B000000 ||| (rm.val <<< 16) ||| ((amt &&& 0x3F) <<< 10)
      ||| (rn.val <<< 5) ||| rd.val)
  | .subReg rd rn rm amt =>
    BitVec.ofNat 32 (0xCB000000 ||| (rm.val <<< 16) ||| ((amt &&& 0x3F) <<< 10)
      ||| (rn.val <<< 5) ||| rd.val)
  | .movZ rd imm hw =>
    BitVec.ofNat 32 (0xD2800000 ||| ((imm &&& 0xFFFF) <<< 5) ||| (hw.val <<< 21) ||| rd.val)
  | .movK rd imm hw =>
    BitVec.ofNat 32 (0xF2800000 ||| ((imm &&& 0xFFFF) <<< 5) ||| (hw.val <<< 21) ||| rd.val)
  | .ldr rt rn imm =>
    BitVec.ofNat 32 (0xF9400000 ||| ((imm &&& 0xFFF) <<< 10) ||| (rn.val <<< 5) ||| rt.val)
  | .str rt rn imm =>
    BitVec.ofNat 32 (0xF9000000 ||| ((imm &&& 0xFFF) <<< 10) ||| (rn.val <<< 5) ||| rt.val)
  | .b imm => BitVec.ofNat 32 (0x14000000 ||| (imm &&& 0x3FFFFFF))
  | .bl imm => BitVec.ofNat 32 (0x94000000 ||| (imm &&& 0x3FFFFFF))
  | .ret rn => BitVec.ofNat 32 (0xD65F0000 ||| (rn.val <<< 5))

end A64

end -- public section
