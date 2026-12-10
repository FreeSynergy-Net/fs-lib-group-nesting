//! Groups, account kinds and whether a membership counts.
//!
//! Pattern: Value Object (group flags, kind marker).

use std::fmt::Debug;

/// What a group id must be: cheap to clone, ordered (for deterministic output), hashable,
/// printable in errors and shareable (the rules are objects that may be used from several threads). Implemented for every such type; nothing to do for callers.
pub trait GroupId: Clone + Ord + std::hash::Hash + Debug + Send + Sync + 'static {}
impl<T: Clone + Ord + std::hash::Hash + Debug + Send + Sync + 'static> GroupId for T {}

/// A group and the few flags the rules need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group<G> {
    /// The group's id.
    pub id: G,
    /// Special-category group (GDPR Art. 9, for example health or religion): no effective edge to
    /// or from a non-sensitive group, never mirrored.
    pub sensitive: bool,
    /// Whether the group is to be mirrored into a directory (ignored for sensitive groups).
    pub mirror: bool,
}

impl<G> Group<G> {
    /// An ordinary group that is mirrored.
    #[must_use]
    pub fn new(id: G) -> Self {
        Self {
            id,
            sensitive: false,
            mirror: true,
        }
    }

    /// Marks the group as sensitive.
    #[must_use]
    pub fn sensitive(mut self) -> Self {
        self.sensitive = true;
        self
    }

    /// Keeps the group out of the directory mirror.
    #[must_use]
    pub fn unmirrored(mut self) -> Self {
        self.mirror = false;
        self
    }

    /// Whether the group is written to a directory: wanted and not sensitive.
    #[must_use]
    pub fn is_mirrored(&self) -> bool {
        self.mirror && !self.sensitive
    }
}

/// What kind of account a person is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// A human.
    Human,
    /// An AI service account: never a member of any group (ADR 0091, 0095).
    Ai,
    /// Nobody knows. Counts like a human until it is marked.
    #[default]
    Unknown,
}

/// Whether a stored membership counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InForce {
    /// The membership counts.
    Yes,
    /// The account is an AI (marked after it joined, or old data): stored, but it does not count.
    KindMismatch,
}
