-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

module UseThrough where

open import Base
open import Through ℕ

one : List
one = zero ∷ []

length-one : length one ≡ suc zero
length-one = refl
