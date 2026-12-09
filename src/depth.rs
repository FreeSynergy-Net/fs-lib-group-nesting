//! The depth limit of the member graph, as an object that can only be lowered.
//!
//! Pattern: Value Object (a limit that carries its own floor rule: parse, don't validate).

use crate::MAX_NESTING_DEPTH;

/// The longest allowed chain of arcs in the member graph. The contract constant
/// [`MAX_NESTING_DEPTH`] is the ceiling; a profile may lower it, never raise it, so a value above
/// the ceiling is cut to it when the object is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Depth(u32);

impl Depth {
    /// A limit of `arcs` arcs, cut to the ceiling.
    #[must_use]
    pub fn new(arcs: u32) -> Self {
        Self(arcs.min(MAX_NESTING_DEPTH))
    }

    /// The ceiling itself: the default until a profile asks for less.
    #[must_use]
    pub fn ceiling() -> Self {
        Self(MAX_NESTING_DEPTH)
    }

    /// The number of arcs.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for Depth {
    fn default() -> Self {
        Self::ceiling()
    }
}
