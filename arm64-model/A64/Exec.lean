-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0
module

public import A64.Decode
public import A64.Insn
public import A64.State

public section

namespace A64

/-! Execution: one instruction applied to the state.

Choices of this cut, all deliberate: an LDR from an unmapped address reads
as zero, and a STR always writes its map, because no faults are modelled
yet; `step` yields `none` when the fetch misses or the word does not
decode. Register 31 is XZR (see `State`). SP is not read or written by any
instruction of this cut. -/

/-- Branch target: PC plus a sign-extended 26-bit imm26, in units of 4
bytes. -/
def branchTarget (pc : Word) (imm26 : Nat) : Word :=
  let off : Word :=
    if imm26 < (1 <<< 25) then BitVec.ofNat 64 imm26
    else -BitVec.ofNat 64 ((1 <<< 26) - imm26)
  pc + off * BitVec.ofNat 64 4

/-- PC after a non-branch instruction: the next word. -/
def nextPc (s : State) : State := { s with pc := s.pc + BitVec.ofNat 64 4 }

/-- Run one instruction. Every instruction moves PC on, except the three
branch forms, which set it to their target. -/
def exec (s : State) (i : Instr) : State :=
  match i with
  | .b imm => { s with pc := branchTarget s.pc imm }
  | .bl imm => writeReg { s with pc := branchTarget s.pc imm } 30 (s.pc + 4)
  | .ret rn => { s with pc := readReg s rn }
  | .addImm rd rn imm => writeReg (nextPc s) rd (readReg s rn + BitVec.ofNat 64 imm)
  | .subImm rd rn imm => writeReg (nextPc s) rd (readReg s rn - BitVec.ofNat 64 imm)
  | .addReg rd rn rm amt =>
    writeReg (nextPc s) rd (readReg s rn + (readReg s rm <<< amt))
  | .subReg rd rn rm amt =>
    writeReg (nextPc s) rd (readReg s rn - (readReg s rm <<< amt))
  | .movZ rd imm hw =>
    writeReg (nextPc s) rd (BitVec.ofNat 64 (imm &&& 0xFFFF) <<< (hw.val * 16))
  | .movK rd imm hw =>
    let sh := hw.val * 16
    let ins := BitVec.ofNat 64 (imm &&& 0xFFFF) <<< sh
    let msk := (BitVec.ofNat 64 0xFFFF) <<< sh
    writeReg (nextPc s) rd ((readReg s rd &&& ~~~msk) ||| ins)
  | .ldr rt rn imm =>
    let addr := readReg s rn + BitVec.ofNat 64 (imm * 8)
    writeReg (nextPc s) rt (match s.mem addr.toNat with
      | some w => w
      | none => 0)
  | .str rt rn imm =>
    let addr := readReg s rn + BitVec.ofNat 64 (imm * 8)
    { nextPc s with mem := fun a => if a == addr.toNat then some (readReg s rt) else s.mem a }

/-- Fetch, decode and run the instruction at the PC. `none` means the fetch
missed or the word does not decode in this cut. -/
def step (s : State) : Option State :=
  match s.code s.pc.toNat with
  | none => none
  | some w => match decode w with
    | none => none
    | some i => some (exec s i)

end A64

end -- public section
