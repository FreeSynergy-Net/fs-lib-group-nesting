//! Typed errors of the checks.
//!
//! Pattern: Value Object (error enum, one variant per rule; it is also the "no" of the decision standard, see `why.rs`).

use crate::depth::DepthLimit;
use std::fmt;

/// Which pair of modes or flags cannot go together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conflict<G> {
    /// An effective edge between a sensitive and a non-sensitive group, in either direction. People
    /// would become effective members of a sensitive group without joining it, or sensitive
    /// membership would flow into an open group. `Single` has no arc and stays allowed.
    SensitiveFlow {
        /// The member side of the offending arc.
        from: G,
        /// The group side of the offending arc.
        to: G,
    },
}

/// Why a change was refused. Nothing is changed when an error is returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NestingError<G> {
    /// A group id that the tree does not know.
    UnknownGroup(G),
    /// A group id that is already in the tree.
    DuplicateGroup(G),
    /// This pair of groups already has an edge, in any mode (use `change_mode`).
    AlreadyThere {
        /// The upper group of the existing edge.
        upper: G,
        /// The lower group of the existing edge.
        lower: G,
    },
    /// There is no such edge.
    NotLinked {
        /// The upper group asked for.
        upper: G,
        /// The lower group asked for.
        lower: G,
    },
    /// The edge would close a cycle in the member graph (after the `TopDown` edges are reversed;
    /// `Single` has no arc). `path` names it: `[u, v, ..., u]`, first group = last group, of several
    /// shortest ways the smallest in id order. A self edge is `[A, A]` in every mode.
    Cycle {
        /// The cycle, closed.
        path: Vec<G>,
    },
    /// A chain of the member graph would be longer than the depth limit.
    TooDeep {
        /// The limit that was applied.
        max: DepthLimit,
    },
    /// Modes or flags do not fit together.
    ModeConflict(Conflict<G>),
    /// An AI account is never a member of a group (ADR 0091, 0095).
    AiNotMember {
        /// The group the AI was to join.
        group: G,
    },
    /// The rules gave no answer (never happens with the standard rules): fail-closed, the change is
    /// refused.
    Undecided,
}

impl<G: fmt::Debug> fmt::Display for NestingError<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownGroup(g) => write!(f, "unknown group {g:?}"),
            Self::DuplicateGroup(g) => write!(f, "group {g:?} already exists"),
            Self::AlreadyThere { upper, lower } => {
                write!(f, "{lower:?} already belongs to {upper:?}")
            }
            Self::NotLinked { upper, lower } => {
                write!(f, "{lower:?} does not belong to {upper:?}")
            }
            Self::Cycle { path } => write!(f, "would close a cycle: {path:?}"),
            Self::TooDeep { max } => write!(f, "nesting deeper than {} edges", max.get()),
            Self::ModeConflict(Conflict::SensitiveFlow { from, to }) => {
                write!(
                    f,
                    "sensitive and open group may not be linked: {from:?} -> {to:?}"
                )
            }
            Self::Undecided => write!(f, "the rules gave no answer"),
            Self::AiNotMember { group } => {
                write!(f, "an AI account is never a member (group {group:?})")
            }
        }
    }
}

impl<G: fmt::Debug> std::error::Error for NestingError<G> {}
