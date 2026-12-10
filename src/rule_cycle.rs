//! The rule "no cycle in the member graph".
//!
//! Pattern: Specification - one rule, one object.

use crate::change::Proposal;
use crate::error::NestingError;
use crate::graph::path;
use crate::group::GroupId;
use crate::mode::Edge;
use crate::rules::Cleared;
use fs_kernel_decision::{Decide, Ruling};

/// Pattern: Specification - no cycle in the MEMBER graph (the arcs, after `TopDown` is turned round).
/// A `Single` edge has no arc and closes none; the self edge is a cycle in every mode. The path is
/// `[u, v, ..., u]`. A change that is not about an edge cannot close one and is answered yes. It never
/// answers "nothing" or "not yet".
#[derive(Clone, Copy, Debug)]
pub struct NoCycle;

impl<'t, G: GroupId + Send + Sync, P: Clone + Ord + 'static> Decide<Proposal<'t, G, P>>
    for NoCycle
{
    type Yes = Cleared;
    type No = NestingError<G>;

    fn decide(&self, given: &Proposal<'t, G, P>) -> Ruling<Cleared, NestingError<G>> {
        let Some(new) = given.change.new_edge() else {
            return Ruling::Yes(Cleared);
        };
        if new.upper == new.lower {
            return Ruling::No(NestingError::Cycle {
                path: vec![new.lower.clone(), new.lower.clone()],
            });
        }
        if let Some((u, v)) = new.arc() {
            let arcs: Vec<(G, G)> = given.others().iter().filter_map(Edge::arc).collect();
            if let Some(mut way) = path(&arcs, &v, &u) {
                way.insert(0, u);
                return Ruling::No(NestingError::Cycle { path: way });
            }
        }
        Ruling::Yes(Cleared)
    }
}
