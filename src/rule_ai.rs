//! The rule "an AI account is never a member".
//!
//! Pattern: Specification - one rule, one object.

use crate::change::Proposal;
use crate::error::NestingError;
use crate::group::{GroupId, Kind};
use crate::rules::Cleared;
use fs_kernel_decision::{Decide, Ruling};

/// Pattern: Specification - an AI account is never a member of a group (ADR 0091, 0095). Only a new
/// member can break it; every other change is answered yes (never "nothing"). It never answers
/// "not yet".
#[derive(Clone, Copy, Debug)]
pub struct AiNotMember;

impl<'t, G: GroupId + Send + Sync, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>>
    for AiNotMember
{
    type Yes = Cleared;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<Cleared, NestingError<G>> {
        match given.change.new_member() {
            Some((group, person)) if given.tree.kind(person) == Kind::Ai => {
                Ruling::No(NestingError::AiNotMember {
                    group: group.clone(),
                })
            }
            _ => Ruling::Yes(Cleared),
        }
    }
}
