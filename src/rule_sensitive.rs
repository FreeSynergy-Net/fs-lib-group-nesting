//! The rule "sensitive and open groups stay apart".
//!
//! Pattern: Specification - one rule, one object.

use crate::change::Proposal;
use crate::error::{Conflict, NestingError};
use crate::group::GroupId;
use crate::rules::Cleared;
use fs_kernel_decision::{Decide, Ruling};

/// Pattern: Specification - no arc of the member graph joins a sensitive and a non-sensitive group,
/// in either direction. For a new edge its arc is looked at; for a change of the flag every arc of
/// the tree, with the flag as asked for. A `Single` edge has no arc and a new member changes no arc:
/// both answer yes (never "nothing"). It never answers "not yet".
#[derive(Clone, Copy, Debug)]
pub struct SensitiveFlow;

impl<'t, G: GroupId + Send + Sync, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>>
    for SensitiveFlow
{
    type Yes = Cleared;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<Cleared, NestingError<G>> {
        let flag = given.change.sensitive_flag();
        let sensitive = |g: &G| match flag {
            Some((asked, value)) if asked == g => value,
            _ => given.tree.group(g).is_some_and(|x| x.sensitive),
        };
        let arcs: Vec<(G, G)> = match (flag, given.change.new_edge()) {
            (Some(_), _) => given.tree.arcs(),
            (None, Some(edge)) => edge.arc().into_iter().collect(),
            (None, None) => Vec::new(),
        };
        for (from, to) in arcs {
            if sensitive(&from) != sensitive(&to) {
                return Ruling::No(NestingError::ModeConflict(Conflict::SensitiveFlow {
                    from,
                    to,
                }));
            }
        }
        Ruling::Yes(Cleared)
    }
}
