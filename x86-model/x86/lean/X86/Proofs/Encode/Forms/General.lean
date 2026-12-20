-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0
module

public import X86.Proofs.Encode.Tactic

@[expose] public section
open X86.Encode.Prover

forms_decode move exchange stack bitOps branch far string port flag segment cache
