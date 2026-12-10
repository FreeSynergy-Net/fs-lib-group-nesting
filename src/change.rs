//! What is asked of the tree, and the question the rules are asked about it.
//!
//! Pattern: Parameter Object (`Proposal` is the one input of every rule) over a small closed
//! enumeration (`Change`); the only `match` over the kinds of change stands in this file, the rules
//! read the change through its questions.

use crate::error::NestingError;
use crate::group::GroupId;
use crate::mode::Edge;
use crate::tree::Tree;

/// A change somebody wants to make to a tree. A closed set: a new kind of change would be a new
/// way to change the tree, not a new rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change<G, P> {
    /// A new edge.
    Link(Edge<G>),
    /// The same pair, another mode (the edge carries the new mode).
    ChangeMode(Edge<G>),
    /// A group becomes (or stops being) sensitive.
    SetSensitive {
        /// The group.
        group: G,
        /// The flag asked for.
        sensitive: bool,
    },
    /// A person becomes a direct member.
    AddMember {
        /// The group.
        group: G,
        /// The person.
        person: P,
    },
}

impl<G: GroupId, P: Clone + Ord + 'static> Change<G, P> {
    /// The edge this change would put into the tree (a new one or the new mode), if it is about an edge.
    #[must_use]
    pub fn new_edge(&self) -> Option<&Edge<G>> {
        match self {
            Self::Link(edge) | Self::ChangeMode(edge) => Some(edge),
            Self::SetSensitive { .. } | Self::AddMember { .. } => None,
        }
    }

    /// The group and the flag asked for, if this is a change of the sensitive flag.
    #[must_use]
    pub fn sensitive_flag(&self) -> Option<(&G, bool)> {
        match self {
            Self::SetSensitive { group, sensitive } => Some((group, *sensitive)),
            Self::Link(_) | Self::ChangeMode(_) | Self::AddMember { .. } => None,
        }
    }

    /// The group and the person, if this change adds a member.
    #[must_use]
    pub fn new_member(&self) -> Option<(&G, &P)> {
        match self {
            Self::AddMember { group, person } => Some((group, person)),
            Self::Link(_) | Self::ChangeMode(_) | Self::SetSensitive { .. } => None,
        }
    }

    /// The groups this change is about.
    #[must_use]
    pub fn groups(&self) -> Vec<&G> {
        match self {
            Self::Link(edge) | Self::ChangeMode(edge) => vec![&edge.lower, &edge.upper],
            Self::SetSensitive { group, .. } | Self::AddMember { group, .. } => vec![group],
        }
    }

    /// The facts that are not a rule of nesting but bookkeeping: the pair is (not) there. These stay
    /// plain errors. That the groups are known is a rule (`KnownGroups`), asked first.
    ///
    /// # Errors
    /// `AlreadyThere`, `NotLinked`.
    pub(crate) fn precondition(&self, tree: &Tree<G, P>) -> Result<(), NestingError<G>> {
        match self {
            Self::Link(edge) => match tree.edge_of(&edge.lower, &edge.upper) {
                Some(_) => Err(NestingError::AlreadyThere {
                    upper: edge.upper.clone(),
                    lower: edge.lower.clone(),
                }),
                None => Ok(()),
            },
            Self::ChangeMode(edge) => match tree.edge_of(&edge.lower, &edge.upper) {
                None => Err(NestingError::NotLinked {
                    upper: edge.upper.clone(),
                    lower: edge.lower.clone(),
                }),
                Some(old) if old.mode == edge.mode => Err(NestingError::AlreadyThere {
                    upper: edge.upper.clone(),
                    lower: edge.lower.clone(),
                }),
                Some(_) => Ok(()),
            },
            Self::SetSensitive { .. } | Self::AddMember { .. } => Ok(()),
        }
    }

    /// Does the change, UNCHECKED: only after the rules said yes, or on a probe copy.
    pub(crate) fn apply(&self, tree: &mut Tree<G, P>) {
        match self {
            Self::Link(edge) => tree.edges.push(edge.clone()),
            Self::ChangeMode(edge) => {
                if let Some(at) = tree.edge_at(&edge.lower, &edge.upper) {
                    tree.edges[at] = edge.clone();
                }
            }
            Self::SetSensitive { group, sensitive } => {
                if let Some(g) = tree.groups.get_mut(group) {
                    g.sensitive = *sensitive;
                }
            }
            Self::AddMember { group, person } => {
                tree.direct
                    .entry(group.clone())
                    .or_default()
                    .insert(person.clone());
            }
        }
    }
}

/// Pattern: Parameter Object - the one input of every rule of nesting: the tree as it is, and the
/// change asked for. A rule reads it and writes nothing.
#[derive(Debug)]
pub struct Proposal<'t, G, P> {
    /// The tree as it is now.
    pub tree: &'t Tree<G, P>,
    /// What is asked.
    pub change: Change<G, P>,
}

impl<'t, G: GroupId, P: Clone + Ord + 'static> Proposal<'t, G, P> {
    /// The question "may `change` be made to `tree`?".
    #[must_use]
    pub fn new(tree: &'t Tree<G, P>, change: Change<G, P>) -> Self {
        Self { tree, change }
    }

    /// The edges of the tree that stay as they are: without the pair the change is about (a
    /// changed mode replaces its edge; for an edge already stored, as in `audit`, it is "the others").
    #[must_use]
    pub fn others(&self) -> Vec<Edge<G>> {
        let same = |e: &Edge<G>| {
            self.change
                .new_edge()
                .is_some_and(|new| new.lower == e.lower && new.upper == e.upper)
        };
        self.tree
            .edges
            .iter()
            .filter(|e| !same(e))
            .cloned()
            .collect()
    }
}
