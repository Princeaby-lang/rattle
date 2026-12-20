-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

-- Names that are spelled like those of Above and Below.
module Other where

open import Base

module Scale where
  weight step more : ℕ
  weight = zero
  step = one
  more = two

data Purse : Set where
  P : Purse
