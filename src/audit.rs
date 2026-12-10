//! Audit of loaded data: what is wrong in a tree that was not built through the checked methods.
//!
//! Pattern: Visitor-like report (walks the state once, collects findings; changes nothing).

use crate::change::{Change, Proposal};
use crate::error::NestingError;
use crate::group::{GroupId, InForce};
use crate::mode::Edge;
use crate::rules::NestingRules;
use crate::tree::Tree;

/// Something wrong in stored data. The data stays as it is; the caller decides what to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding<G, P> {
    /// A stored membership of an AI account: it does not count.
    KindMismatch {
        /// The group.
        group: G,
        /// The person.
        person: P,
    },
    /// An edge that would be refused today (cycle, too deep, sensitive flow).
    EdgeInvalid {
        /// The edge.
        edge: Edge<G>,
        /// Why it would be refused.
        error: NestingError<G>,
    },
}

impl<G: GroupId, P: Clone + Ord + 'static> Tree<G, P> {
    /// Checks every edge against the others and every membership against its group. Findings come
    /// in a fixed order: edges as stored, then memberships by group and person.
    #[must_use]
    pub fn audit(&self) -> Vec<Finding<G, P>> {
        let mut out = Vec::new();
        let rules = NestingRules::standard(self.max_depth);
        for edge in &self.edges {
            let ask = Proposal::new(self, Change::Link(edge.clone()));
            if let Err(error) = rules.verdict(&ask) {
                out.push(Finding::EdgeInvalid {
                    edge: edge.clone(),
                    error,
                });
            }
        }
        for (group, people) in &self.direct {
            for person in people {
                if self.in_force(group, person) == InForce::KindMismatch {
                    out.push(Finding::KindMismatch {
                        group: group.clone(),
                        person: person.clone(),
                    });
                }
            }
        }
        out
    }
}
