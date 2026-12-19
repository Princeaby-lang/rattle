-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0

import A64

namespace A64Test

/-! Words outside this cut's scope must decode to `none`, so a wrong or
uncovered encoding can never decode to a wrong instruction. The words
below were assembled with llvm-mc. -/

open A64

theorem add32IsNone : decode 0x11000420 = none := by decide -- add w0, w1, #1
theorem addSetsFlagsIsNone : decode 0xB1000420 = none := by decide -- adds x0, x1, #1
theorem lsrShiftIsNone : decode 0x8B420C20 = none := by decide -- add x0, x1, x2, lsr #3
theorem movz32IsNone : decode 0x52800020 = none := by decide -- movz w0, #1

-- `sub sp, sp, #8`: real A64 reads the 31 fields as SP; this cut reads
-- them as XZR everywhere (README, "Scope"), so the word decodes but does
-- nothing useful. Pinned here so the limitation is visible in the tests,
-- not only in prose.
theorem spOperandDecodesAsXzr : decode 0xD10023FF = some (.subImm 31 31 8) := by decide

end A64Test
