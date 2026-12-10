//! The rules of nesting as objects of the decision standard, and their composition.
//!
//! Pattern: Specification as a Composite (the standard's `All` over one object per rule). Each
//! rule answers yes or no, never "nothing" and never "not yet": the tree is in memory and every rule
//! has a say about every change.

use crate::change::Proposal;
use crate::depth::DepthLimit;
use crate::effect::NestingEffect;
use crate::error::NestingError;
use crate::group::GroupId;
use crate::rule_ai::AiNotMember;
use crate::rule_cycle::NoCycle;
use crate::rule_depth::WithinDepth;
use crate::rule_known::KnownGroups;
use crate::rule_sensitive::SensitiveFlow;
use fs_kernel_decision::{All, Decide, Ruling};

/// Pattern: Null Object - what a rule that is satisfied (or has nothing against this kind of change)
/// says with its yes. A satisfied rule answers yes, never "nothing": an AND with one "nothing" is
/// "nothing" and grants nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cleared;

/// A rule of nesting: any rule over a [`Proposal`] with a [`Cleared`] yes and a [`NestingError`] no.
type Rule<G, P> = Box<dyn for<'t> Decide<Proposal<'t, G, P>, Yes = Cleared, No = NestingError<G>>>;

/// Pattern: Composite - the standard rules in the fixed order known groups, cycle, depth, sensitive flow, AI. Yes
/// carries the [`NestingEffect`] of the change (computed only on yes; deciding writes nothing); no
/// is the first refusal.
pub struct NestingRules<G, P> {
    /// `None` only if the standard refuses an empty list, which this list is not: then every ask
    /// answers "nothing" and the caller refuses (fail-closed).
    checks: Option<All<Rule<G, P>>>,
}

impl<G: GroupId + Send + Sync + 'static, P: Clone + Ord + 'static> NestingRules<G, P> {
    /// The standard rules with `limit` as the depth limit.
    #[must_use]
    pub fn standard(limit: DepthLimit) -> Self {
        let rules: Vec<Rule<G, P>> = vec![
            Box::new(KnownGroups),
            Box::new(NoCycle),
            Box::new(WithinDepth::new(limit)),
            Box::new(SensitiveFlow),
            Box::new(AiNotMember),
        ];
        Self {
            checks: All::of(rules).ok(),
        }
    }

    /// Only the yes or no of the rules, without the effect (what `link` and the other changes ask).
    ///
    /// # Errors
    /// The first refusal; `Undecided` if the rules gave no answer.
    pub(crate) fn verdict(&self, given: &Proposal<'_, G, P>) -> Result<(), NestingError<G>> {
        match self.checks.as_ref().map(|all| all.decide(given)) {
            Some(Ruling::Yes(_)) => Ok(()),
            Some(Ruling::No(error)) => Err(error),
            Some(Ruling::Nothing | Ruling::NotYet(_)) | None => Err(NestingError::Undecided),
        }
    }
}

impl<'t, G: GroupId + Send + Sync + 'static, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>>
    for NestingRules<G, P>
{
    type Yes = NestingEffect;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<NestingEffect, NestingError<G>> {
        match self.verdict(given) {
            Ok(()) => Ruling::Yes(given.effect()),
            Err(error) => Ruling::No(error),
        }
    }
}
