// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Rule-role classification shared by `omega`, `grind_qf`, and `grind`.
//!
//! A ruleset (such as `native.Int.linear`) mixes three kinds of lemmas:
//! - forward rules turning an unread or denied premise (`P` or `¬ P`) into facts the solver reads,
//! - backward rules turning an unread or extensionality goal into readable premises, and
//! - atom/trigger lemmas fired by calls and operations in context.

use crate::omega::kit::Kit;
use crate::tc::Tc;
use antt_values::{Cx, DataId, Val, View};

/// How a lemma turns between user statements and the arithmetic / e-graph core.
///
/// `omega` instantiates `P = T = omega::rules::Pattern`;
/// `grind` instantiates `P = grind::says::St`, `T = (grind::terms::N, grind::terms::N)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnRole<P, T = P> {
    /// Fired by calls/atoms in context rather than by turning a statement directly.
    #[default]
    AtAtoms,
    /// Turns an unread premise (`denied == false`) or a denial `¬ P` (`denied == true`) forward.
    Forward { pattern: P, denied: bool },
    /// Turns an unread or extensionality goal backward into its premises.
    Backward(T),
}

impl<P, T> TurnRole<P, T> {
    pub fn is_forward(&self) -> bool {
        matches!(self, Self::Forward { .. })
    }

    pub fn is_backward(&self) -> bool {
        matches!(self, Self::Backward(_))
    }

    pub fn is_turning(&self) -> bool {
        !matches!(self, Self::AtAtoms)
    }

    pub fn forward_denied(&self) -> Option<&P> {
        match self {
            Self::Forward {
                pattern,
                denied: true,
            } => Some(pattern),
            _ => None,
        }
    }

    pub fn backward(&self) -> Option<&T> {
        match self {
            Self::Backward(target) => Some(target),
            _ => None,
        }
    }
}

/// Whether `ty` forces to the data type `d`.
pub fn is_data(tc: &mut Tc, ty: Val, d: DataId) -> bool {
    let ty = tc.m.force(ty);
    matches!(tc.m.view(ty), View::Data(its, ..) if its == d)
}

/// `A`, of `A → ⊥`.
pub fn denied(tc: &mut Tc, kit: &Kit, ty: Val) -> Option<Val> {
    let (dom, pi) = tc.term_pi(ty)?;
    let x = tc.rigid(dom).1;
    let cod = tc.m.pi_cod(pi, x);
    is_data(tc, cod, kit.bottom.0).then_some(dom)
}

/// Whether an argument of type `dom` in `pi` acts as a non-dependent premise (and is not `ℕ`).
pub fn is_premise_like(tc: &mut Tc, cx: Cx, kit: &Kit, dom: Val, pi: Val) -> bool {
    !is_data(tc, dom, kit.nat.0) && tc.nothing_depends_on_it(cx, pi)
}

/// No universe, and no data type without an index: a function at hand that ends there is more likely an operation than a proof.
pub fn may_be_proved_at_hand(tc: &mut Tc, ty: Val) -> bool {
    let ty = tc.m.force(ty);
    match tc.m.view(ty) {
        View::Type(_) => false,
        View::Data(d, _, _, args) => args.len() > tc.m.data(d).params.len(),
        _ => true,
    }
}
