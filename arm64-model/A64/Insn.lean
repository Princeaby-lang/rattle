-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0
module

public section

namespace A64

/-! The instruction forms of this cut: 64-bit A64, user mode. Register
fields are X0..X31. Immediates are held as `Nat` in their encoded range:
constructors are built by `decode`, or by tests with in-range values;
`encode` masks whatever it places. -/

/-- One A64 instruction. -/
inductive Instr
  /-- `ADD Xrd, Xrn, #imm12` (no shift). -/
  | addImm (rd rn : Fin 32) (imm12 : Nat)
  /-- `SUB Xrd, Xrn, #imm12` (no shift). -/
  | subImm (rd rn : Fin 32) (imm12 : Nat)
  /-- `ADD Xrd, Xrn, Xrm, LSL #amt`. -/
  | addReg (rd rn rm : Fin 32) (amt : Nat)
  /-- `SUB Xrd, Xrn, Xrm, LSL #amt`. -/
  | subReg (rd rn rm : Fin 32) (amt : Nat)
  /-- `MOVZ Xrd, #imm16, LSL #(hw * 16)`. -/
  | movZ (rd : Fin 32) (imm16 : Nat) (hw : Fin 4)
  /-- `MOVK Xrd, #imm16, LSL #(hw * 16)`. -/
  | movK (rd : Fin 32) (imm16 : Nat) (hw : Fin 4)
  /-- `LDR Xt, [Xrn, #imm12 * 8]`. -/
  | ldr (rt rn : Fin 32) (imm12 : Nat)
  /-- `STR Xt, [Xrn, #imm12 * 8]`. -/
  | str (rt rn : Fin 32) (imm12 : Nat)
  /-- `B`, PC-relative, target `PC + imm26 * 4` with imm26 signed. -/
  | b (imm26 : Nat)
  /-- `BL`, PC-relative, target `PC + imm26 * 4` with imm26 signed;
  the return address `PC + 4` goes to X30. -/
  | bl (imm26 : Nat)
  /-- `RET Xrn`: branch to the address in `Xrn`. -/
  | ret (rn : Fin 32)
  deriving DecidableEq

end A64

end -- public section
