-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0

-- Clauses that take more arguments than the declared type shows, because the type ends in a
-- defined name that unfolds to a function type. Where one clause has a variable at such an
-- argument and another matches on it, the clauses must still be printed with the same arguments.
module Arity where

open import Base

data Bits : Set where
  []  : Bits
  _∷_ : Bol → Bits → Bits

Pat : Set
Pat = ℕ → Bol

lokupP : Bits → Pat
lokupP []       i       = true
lokupP (b ∷ bs) zero    = b
lokupP (b ∷ bs) (suc i) = lokupP bs i

lokupP-it : lokupP (false ∷ (true ∷ [])) (suc zero) ≡ true
lokupP-it = refl

-- two arguments more than the type shows: a match on the first of them, and on the last
Pat2 : Set
Pat2 = ℕ → ℕ → Bol

lok2 : Bits → Pat2
lok2 []       i       j = true
lok2 (b ∷ bs) zero    j = b
lok2 (b ∷ bs) (suc i) j = lok2 bs i j

lok3 : Bits → Pat2
lok3 []       i j       = true
lok3 (b ∷ bs) i zero    = b
lok3 (b ∷ bs) i (suc j) = lok3 bs i j

-- an absurd clause beside them: it is padded to the arguments the others are printed with
data ⊥ : Set where

NonEmpty : Bits → Set
NonEmpty []       = ⊥
NonEmpty (b ∷ bs) = Bol

lokupM : (bs : Bits) → NonEmpty bs → Pat
lokupM []             ()
lokupM (b ∷ [])       _ i       = b
lokupM (b ∷ (c ∷ bs)) _ zero    = c
lokupM (b ∷ (c ∷ bs)) _ (suc i) = b

lok2-it : lok2 (false ∷ (true ∷ [])) (suc zero) zero ≡ true
lok2-it = refl

lok3-it : lok3 (false ∷ (true ∷ [])) zero (suc zero) ≡ true
lok3-it = refl

lokupM-it : lokupM (false ∷ (true ∷ [])) true zero ≡ true
lokupM-it = refl
