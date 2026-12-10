//! The rule "the groups of a change are in the tree".
//!
//! Pattern: Specification - one rule, one object.

use crate::change::Proposal;
use crate::error::NestingError;
use crate::group::GroupId;
use crate::rules::Cleared;
use fs_kernel_decision::{Decide, Ruling};

/// Pattern: Specification - every group a change is about is in the tree; the first unknown one is
/// `UnknownGroup` (kind not-found). It stands first in the composition, so the verdict is fail-closed
/// by itself, whoever asks. It never answers "nothing" or "not yet".
#[derive(Clone, Copy, Debug)]
pub struct KnownGroups;

impl<'t, G: GroupId, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>> for KnownGroups {
    type Yes = Cleared;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<Cleared, NestingError<G>> {
        for group in given.change.groups() {
            if given.tree.group(group).is_none() {
                return Ruling::No(NestingError::UnknownGroup(group.clone()));
            }
        }
        Ruling::Yes(Cleared)
    }
}
