-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

module PartOp where

open import Base

-- an operator one of whose name parts PartOwn has as a constructor of its own
infixr 6 _and_
_and_ : Bool → Bool → Bool
true  and b = b
false and b = false
