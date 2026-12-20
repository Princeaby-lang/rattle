-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0
module

public import X86.Proofs.Encode.Tactic

@[expose] public section
open X86.Encode.Prover

forms_decode state system privileged wait tsx cet uintr vmx svm confidential
