-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0

module Base where

data ℕ : Set where
  zero : ℕ
  suc  : ℕ → ℕ

data Bol : Set where
  false : Bol
  true  : Bol

data _≡_ {A : Set} (x : A) : A → Set where
  refl : x ≡ x
