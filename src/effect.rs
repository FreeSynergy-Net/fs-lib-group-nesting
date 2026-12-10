//! What an edge would change, as numbers (for a consent dialog that shows no names).
//!
//! Pattern: Value Object (the numbers; the yes of `NestingRules`) + Memento-like probe (the change is tried on a copy of the
//! tree, so the real tree is never touched).

use crate::change::{Change, Proposal};
use crate::error::NestingError;
use crate::group::GroupId;
use crate::mode::{Edge, Mode};
use crate::rules::NestingRules;
use crate::tree::Tree;
use fs_kernel_decision::{Decide, Ruling};
use std::collections::{BTreeMap, BTreeSet};

/// The effect of adding an edge or changing its mode, over the whole closure: also groups far
/// above or below and siblings reached over mixed paths. Numbers only: the other side learns
/// nothing about members it may not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestingEffect {
    /// The mode asked for; `None` if the change is not about an edge.
    pub mode: Option<Mode>,
    /// How many groups would get different effective members.
    pub groups_affected: u32,
    /// Persons who would become an effective member of at least one more group.
    pub persons_gained: u32,
    /// Persons who would lose the effective membership of at least one group (mode change).
    pub persons_lost: u32,
}

impl<G: GroupId, P: Clone + Ord + 'static> Tree<G, P> {
    fn member_sets(&self) -> BTreeMap<G, BTreeSet<P>> {
        self.groups
            .keys()
            .map(|g| {
                let people = self.effective_members(g).into_iter().map(|m| m.person);
                (g.clone(), people.collect())
            })
            .collect()
    }
}

impl<G: GroupId, P: Clone + Ord + 'static> Proposal<'_, G, P> {
    /// What the change would do, over the whole closure: tried on a copy, the tree itself is not
    /// touched. Asked only for a change the rules said yes to.
    pub(crate) fn effect(&self) -> NestingEffect {
        let mut probe = self.tree.clone();
        self.change.apply(&mut probe);
        let (before, after) = (self.tree.member_sets(), probe.member_sets());
        let (mut gained, mut lost) = (BTreeSet::new(), BTreeSet::new());
        let mut affected = 0_u32;
        for (g, old) in &before {
            let new = &after[g];
            if old != new {
                affected += 1;
                gained.extend(new.difference(old).cloned());
                lost.extend(old.difference(new).cloned());
            }
        }
        let count = |s: &BTreeSet<P>| u32::try_from(s.len()).unwrap_or(u32::MAX);
        NestingEffect {
            mode: self.change.new_edge().map(|e| e.mode),
            groups_affected: affected,
            persons_gained: count(&gained),
            persons_lost: count(&lost),
        }
    }
}

impl<G: GroupId, P: Clone + Ord + 'static> Tree<G, P> {
    /// What `link` (or, if the pair already has an edge, `change_mode`) would change. The tree
    /// itself stays as it is. The effect is only given for a change that would be accepted.
    ///
    /// # Errors
    /// The error `link` or `change_mode` would give.
    pub fn nesting_effect(
        &self,
        lower: &G,
        upper: &G,
        mode: Mode,
    ) -> Result<NestingEffect, NestingError<G>> {
        let edge = Edge::new(upper.clone(), lower.clone(), mode);
        let change = if self.edge_of(lower, upper).is_some() {
            Change::ChangeMode(edge)
        } else {
            Change::Link(edge)
        };
        change.precondition(self)?;
        match NestingRules::standard(self.max_depth).decide(&Proposal::new(self, change)) {
            Ruling::Yes(effect) => Ok(effect),
            Ruling::No(error) => Err(error),
            Ruling::Nothing | Ruling::NotYet(_) => Err(NestingError::Undecided),
        }
    }
}
