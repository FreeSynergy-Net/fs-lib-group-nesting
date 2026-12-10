//! The depth limit of the member graph, as an object that can only be lowered.
//!
//! Pattern: Value Object (a limit that carries its own floor rule: parse, don't validate).

/// The structural ceiling of the limit (contract `fs-group-directory`): a security floor that no
/// caller and no profile may raise. It is private on purpose: the default and every lower limit come
/// in as data, handed to [`DepthLimit::new`].
const CEILING: u32 = 16;

/// The longest allowed chain of arcs in the member graph (`Single` edges have no arc and do not
/// count; 16 arcs are 17 groups). The caller hands in the limit it wants (from a profile); a value
/// above the ceiling is cut to it when the object is made, so the limit can only be lowered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DepthLimit(u32);

impl DepthLimit {
    /// A limit of `arcs` arcs, cut to the ceiling.
    #[must_use]
    pub fn new(arcs: u32) -> Self {
        Self(arcs.min(CEILING))
    }

    /// The ceiling itself: what a tree applies until the caller hands in a lower limit.
    #[must_use]
    pub fn ceiling() -> Self {
        Self(CEILING)
    }

    /// The number of arcs.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for DepthLimit {
    fn default() -> Self {
        Self::ceiling()
    }
}
