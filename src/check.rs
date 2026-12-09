//! The checks for one edge against the other edges: cycles, depth, sensitive flow (all on the member
//! graph; the contract rule of `fs-group-directory`).
//!
//! Pattern: Specification (each rule is a small function; `check_edge` composes them in a fixed
//! order, the same for every caller).

use crate::depth::Depth;
use crate::error::{Conflict, NestingError};
use crate::graph::{longest, path};
use crate::group::{Group, GroupId};
use crate::mode::Edge;
use std::collections::BTreeMap;

pub(crate) type Groups<G> = BTreeMap<G, Group<G>>;

/// Cycles in the MEMBER graph only (the arcs, after `TopDown` is turned round). A `Single` edge has
/// no arc and closes none, so a cycle that is closed by a `Single` edge is allowed. The self edge is
/// a cycle in every mode. The path is `[u, v, ..., u]`.
fn check_cycles<G: GroupId>(others: &[Edge<G>], new: &Edge<G>) -> Result<(), NestingError<G>> {
    if new.upper == new.lower {
        return Err(NestingError::Cycle {
            path: vec![new.lower.clone(), new.lower.clone()],
        });
    }
    if let Some((u, v)) = new.arc() {
        let arcs: Vec<(G, G)> = others.iter().filter_map(Edge::arc).collect();
        if let Some(mut way) = path(&arcs, &v, &u) {
            way.insert(0, u);
            return Err(NestingError::Cycle { path: way });
        }
    }
    Ok(())
}

/// Depth of the member graph, counted in arcs, against the limit that was handed in.
fn check_depth<G: GroupId>(
    others: &[Edge<G>],
    new: &Edge<G>,
    max: Depth,
) -> Result<(), NestingError<G>> {
    let mut arcs: Vec<(G, G)> = others.iter().filter_map(Edge::arc).collect();
    arcs.extend(new.arc());
    if longest(&arcs) > max.get() {
        return Err(NestingError::TooDeep { max });
    }
    Ok(())
}

/// Sensitive flow: an arc whose ends differ in `sensitive`, in either direction.
pub(crate) fn check_sensitive<G: GroupId>(
    groups: &Groups<G>,
    arcs: &[(G, G)],
) -> Result<(), NestingError<G>> {
    let sensitive = |g: &G| groups.get(g).is_some_and(|x| x.sensitive);
    for (u, v) in arcs {
        if sensitive(u) != sensitive(v) {
            return Err(NestingError::ModeConflict(Conflict::SensitiveFlow {
                from: u.clone(),
                to: v.clone(),
            }));
        }
    }
    Ok(())
}

/// Checks `new` against `others` (the edges without `new`): cycles, depth, sensitive.
pub(crate) fn check_edge<G: GroupId>(
    groups: &Groups<G>,
    others: &[Edge<G>],
    new: &Edge<G>,
    max: Depth,
) -> Result<(), NestingError<G>> {
    check_cycles(others, new)?;
    check_depth(others, new, max)?;
    let arc: Vec<(G, G)> = new.arc().into_iter().collect();
    check_sensitive(groups, &arc)
}
