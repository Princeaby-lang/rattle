-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: LicenseRef-MITNC-1.0

module ParamF (F : Set → Set) where

open import Base

data Wrap : Set where
  wrap : F ℕ → Wrap

unwrap : Wrap → F ℕ
unwrap (wrap x) = x
