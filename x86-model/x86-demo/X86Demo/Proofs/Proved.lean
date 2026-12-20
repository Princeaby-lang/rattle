-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0
import X86.Profs.Proved
import X86User.Profs.Proved
import X86Demo.Profs.Correct

/-! The build fails here if the theorem has no prof or the demo uses extra axioms. -/

example : X86.Demo.CompilerCorrect := X86.Demo.compilerCorrect

run_cmd X86.checkProved `X86Demo
