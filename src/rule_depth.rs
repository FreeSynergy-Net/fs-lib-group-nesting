//! The rule "the member graph stays within the depth limit".
//!
//! Pattern: Specification - one rule, one object.

use crate::change::Proposal;
use crate::depth::DepthLimit;
use crate::error::NestingError;
use crate::graph::longest;
use crate::group::GroupId;
use crate::mode::Edge;
use crate::rules::Cleared;
use fs_kernel_decision::{Decide, Ruling};

/// Pattern: Specification - the longest chain of arcs of the member graph, with the change made, is
/// at most the [`DepthLimit`] handed in (data, never a constant here). A change that is not about an
/// edge, and a `Single` edge, add no arc: yes. It never answers "nothing" or "not yet".
#[derive(Clone, Copy, Debug)]
pub struct WithinDepth(DepthLimit);

impl WithinDepth {
    /// The rule with `limit`.
    #[must_use]
    pub fn new(limit: DepthLimit) -> Self {
        Self(limit)
    }
}

impl<'t, G: GroupId + Send + Sync, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>>
    for WithinDepth
{
    type Yes = Cleared;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<Cleared, NestingError<G>> {
        let Some(new) = given.change.new_edge() else {
            return Ruling::Yes(Cleared);
        };
        let mut arcs: Vec<(G, G)> = given.others().iter().filter_map(Edge::arc).collect();
        arcs.extend(new.arc());
        if longest(&arcs) > self.0.get() {
            return Ruling::No(NestingError::TooDeep { max: self.0 });
        }
        Ruling::Yes(Cleared)
    }
}
