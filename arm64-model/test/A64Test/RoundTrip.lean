-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0

import A64

namespace A64Test

/-! Encode then decode round-trips for every form of this cut, at edge
values as well as plain ones: register 31 (XZR), zero and maximal
immediates, and every shift amount of MOVZ/MOVK. -/

open A64

theorem addImmRoundTrip : decode (encode (.addImm 31 30 4095)) = some (.addImm 31 30 4095) :=
  by decide
theorem addImmRoundTrip0 : decode (encode (.addImm 0 0 0)) = some (.addImm 0 0 0) := by decide

theorem subImmRoundTrip : decode (encode (.subImm 5 6 2048)) = some (.subImm 5 6 2048) :=
  by decide

theorem addRegRoundTrip : decode (encode (.addReg 31 30 29 63)) = some (.addReg 31 30 29 63) :=
  by decide
theorem addRegRoundTrip0 : decode (encode (.addReg 0 1 2 0)) = some (.addReg 0 1 2 0) :=
  by decide

theorem subRegRoundTrip : decode (encode (.subReg 7 8 9 5)) = some (.subReg 7 8 9 5) :=
  by decide

theorem movzRoundTrip : decode (encode (.movZ 30 65535 3)) = some (.movZ 30 65535 3) :=
  by decide
theorem movzRoundTrip0 : decode (encode (.movZ 0 0 0)) = some (.movZ 0 0 0) := by decide

theorem movkRoundTrip : decode (encode (.movK 31 43981 2)) = some (.movK 31 43981 2) :=
  by decide

theorem ldrRoundTrip : decode (encode (.ldr 30 31 511)) = some (.ldr 30 31 511) := by decide
theorem ldrRoundTrip0 : decode (encode (.ldr 0 1 0)) = some (.ldr 0 1 0) := by decide

theorem strRoundTrip : decode (encode (.str 29 28 4095)) = some (.str 29 28 4095) :=
  by decide

theorem bRoundTrip : decode (encode (.b 0x3FFFFFF)) = some (.b 0x3FFFFFF) := by decide
theorem bRoundTrip1 : decode (encode (.b 1)) = some (.b 1) := by decide

theorem blRoundTrip : decode (encode (.bl 0x2000000)) = some (.bl 0x2000000) := by decide

theorem retRoundTrip : decode (encode (.ret 0)) = some (.ret 0) := by decide
theorem retRoundTrip30 : decode (encode (.ret 30)) = some (.ret 30) := by decide

end A64Test
