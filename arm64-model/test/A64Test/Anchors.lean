-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0

import A64

namespace A64Test

/-! The ten anchor words of issue #7, public Armv8-A values: each must
encode to the given word and decode back to the instruction built here.
These were also checked against instructions assembled with llvm-mc. -/

open A64

theorem addImmAnchor : encode (.addImm 0 1 1) = 0x91000420 := by decide
theorem addImmDecodes : decode 0x91000420 = some (.addImm 0 1 1) := by decide

theorem subImmAnchor : encode (.subImm 0 1 1) = 0xD1000420 := by decide
theorem subImmDecodes : decode 0xD1000420 = some (.subImm 0 1 1) := by decide

theorem addRegAnchor : encode (.addReg 0 1 2 0) = 0x8B020020 := by decide
theorem addRegDecodes : decode 0x8B020020 = some (.addReg 0 1 2 0) := by decide

theorem movzAnchor : encode (.movZ 0 1 0) = 0xD2800020 := by decide
theorem movzDecodes : decode 0xD2800020 = some (.movZ 0 1 0) := by decide

theorem movkAnchor : encode (.movK 0 1 1) = 0xF2A00020 := by decide
theorem movkDecodes : decode 0xF2A00020 = some (.movK 0 1 1) := by decide

theorem ldrAnchor : encode (.ldr 0 1 0) = 0xF9400020 := by decide
theorem ldrDecodes : decode 0xF9400020 = some (.ldr 0 1 0) := by decide

theorem strAnchor : encode (.str 0 1 0) = 0xF9000020 := by decide
theorem strDecodes : decode 0xF9000020 = some (.str 0 1 0) := by decide

theorem bAnchor : encode (.b 0) = 0x14000000 := by decide
theorem bDecodes : decode 0x14000000 = some (.b 0) := by decide

theorem blAnchor : encode (.bl 0) = 0x94000000 := by decide
theorem blDecodes : decode 0x94000000 = some (.bl 0) := by decide

theorem retAnchor : encode (.ret 30) = 0xD65F03C0 := by decide
theorem retDecodes : decode 0xD65F03C0 = some (.ret 30) := by decide

end A64Test
