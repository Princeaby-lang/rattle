-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

{-# OPTIONS --cubical --guardedness #-}
module Slip.SplitDep where

open import Cubical.Data.Nat.Base

-- A definition 'split' in a submodule called 'g': the converter spells it 'g-split'.
module g where
  split : ℕ → ℕ → ℕ
  split _ _ = suc (suc (suc (suc (suc zero))))
