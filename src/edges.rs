//! Changing edges (`link`, `change_mode`, `unlink`) and the effective arcs of the membership graph.
//!
//! Pattern: Command-style methods on the aggregate (ask the rules first, change only on yes; on error
//! nothing changes) + Specification (the arc rule lives in `Edge::arc`, the arcs of the member graph in `arcs`).

use crate::change::Change;
use crate::error::NestingError;
use crate::group::GroupId;
use crate::mode::{Edge, Mode};
use crate::tree::Tree;

impl<G: GroupId, P: Clone + Ord + 'static> Tree<G, P> {
    /// Links `lower` under `upper` with `mode`. Asks the rules and writes only on yes.
    ///
    /// # Errors
    /// `UnknownGroup`; `AlreadyThere` (the pair has an edge in any mode); `Cycle`
    /// (member graph only, self edge = `[A, A]`); `TooDeep`; `ModeConflict`.
    pub fn link(&mut self, lower: &G, upper: &G, mode: Mode) -> Result<Edge<G>, NestingError<G>> {
        let edge = Edge::new(upper.clone(), lower.clone(), mode);
        let change = Change::Link(edge.clone());
        self.admit(&change)?;
        change.apply(self);
        Ok(edge)
    }

    /// Like `link`, with the default mode of the tree.
    ///
    /// # Errors
    /// As `link`.
    pub fn link_default(&mut self, lower: &G, upper: &G) -> Result<Edge<G>, NestingError<G>> {
        self.link(lower, upper, self.default_mode)
    }

    /// Changes the mode of an edge; the rules run without the old edge.
    ///
    /// # Errors
    /// `NotLinked`; `AlreadyThere` if the mode is already this one; otherwise as `link`.
    pub fn change_mode(
        &mut self,
        lower: &G,
        upper: &G,
        mode: Mode,
    ) -> Result<Edge<G>, NestingError<G>> {
        let new = Edge::new(upper.clone(), lower.clone(), mode);
        let change = Change::ChangeMode(new.clone());
        self.admit(&change)?;
        change.apply(self);
        Ok(new)
    }

    /// Removes an edge.
    ///
    /// # Errors
    /// `NotLinked`.
    pub fn unlink(&mut self, lower: &G, upper: &G) -> Result<Edge<G>, NestingError<G>> {
        let at = self
            .edges
            .iter()
            .position(|e| e.lower == *lower && e.upper == *upper)
            .ok_or_else(|| NestingError::NotLinked {
                upper: upper.clone(),
                lower: lower.clone(),
            })?;
        Ok(self.edges.remove(at))
    }

    /// The arcs of the member graph `(member, of)`: every edge but `Single`.
    pub(crate) fn arcs(&self) -> Vec<(G, G)> {
        self.edges.iter().filter_map(Edge::arc).collect()
    }
}
