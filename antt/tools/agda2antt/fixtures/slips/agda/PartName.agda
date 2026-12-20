-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

module PartName where

open import Base

-- a FUNCTION whose name is a name part of an operator that PartUse declares
then : ℕ → ℕ
then n = suc n

-- a DATA CONSTRUCTOR whose name is another of its parts
data D : Set where
  else  : D
  other : D
