-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

-- A data type with a constructor called item, and another constructor beside it.
module Shelf where

open import Base

data Shelf : Set where
  empty : Shelf
  item  : ℕ → Shelf
