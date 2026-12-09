//! The tree: groups, edges, account kinds and direct members, with the checked ways to change them.
//!
//! Pattern: Aggregate (one object owns all state; every change goes through a method that checks
//! the rules first and changes nothing on error) + Builder-style loaders (`from_parts` for stored
//! data that is NOT checked, see `audit`).

use crate::check::{Groups, check_sensitive};
use crate::depth::Depth;
use crate::error::NestingError;
use crate::group::{Group, GroupId, InForce, Kind};
use crate::mode::{Edge, Mode};
use std::collections::{BTreeMap, BTreeSet};

/// A forest of groups with edges, account kinds and direct members. `G` = group id, `P` = person id.
#[derive(Clone, Debug)]
pub struct Tree<G, P> {
    pub(crate) default_mode: Mode,
    pub(crate) max_depth: Depth,
    pub(crate) groups: Groups<G>,
    pub(crate) edges: Vec<Edge<G>>,
    pub(crate) kinds: BTreeMap<P, Kind>,
    pub(crate) direct: BTreeMap<G, BTreeSet<P>>,
}

impl<G: GroupId, P: Clone + Ord> Tree<G, P> {
    /// An empty tree. `default_mode` is the mode `link_default` uses (one default per tree).
    #[must_use]
    pub fn new(default_mode: Mode) -> Self {
        Self {
            default_mode,
            max_depth: Depth::default(),
            groups: BTreeMap::new(),
            edges: Vec::new(),
            kinds: BTreeMap::new(),
            direct: BTreeMap::new(),
        }
    }

    /// Loads stored state WITHOUT checking it (old data, restore). Use `audit` to see what is
    /// wrong. The effective computation stays safe on such data: a membership of an AI account does
    /// not count, cycles terminate.
    #[must_use]
    pub fn from_parts(
        default_mode: Mode,
        groups: Vec<Group<G>>,
        edges: Vec<Edge<G>>,
        kinds: Vec<(P, Kind)>,
        members: Vec<(G, P)>,
    ) -> Self {
        let mut tree = Self::new(default_mode);
        tree.groups = groups.into_iter().map(|g| (g.id.clone(), g)).collect();
        tree.edges = edges;
        tree.kinds = kinds.into_iter().collect();
        for (g, p) in members {
            tree.direct.entry(g).or_default().insert(p);
        }
        tree
    }

    /// The same tree with another depth limit (a profile may only lower it, see [`Depth`]).
    #[must_use]
    pub fn with_max_depth(mut self, max: Depth) -> Self {
        self.max_depth = max;
        self
    }

    /// The depth limit that `link` and `change_mode` apply.
    #[must_use]
    pub fn max_depth(&self) -> Depth {
        self.max_depth
    }

    /// The default mode of this tree.
    #[must_use]
    pub fn default_mode(&self) -> Mode {
        self.default_mode
    }

    /// All groups, ordered by id.
    pub fn groups(&self) -> impl Iterator<Item = &Group<G>> {
        self.groups.values()
    }

    /// One group.
    #[must_use]
    pub fn group(&self, id: &G) -> Option<&Group<G>> {
        self.groups.get(id)
    }

    /// All edges in the order they were added.
    #[must_use]
    pub fn edges(&self) -> &[Edge<G>] {
        &self.edges
    }

    /// Adds a group.
    ///
    /// # Errors
    /// `DuplicateGroup` if the id exists.
    pub fn add_group(&mut self, group: Group<G>) -> Result<(), NestingError<G>> {
        if self.groups.contains_key(&group.id) {
            return Err(NestingError::DuplicateGroup(group.id));
        }
        self.groups.insert(group.id.clone(), group);
        Ok(())
    }

    pub(crate) fn known(&self, id: &G) -> Result<(), NestingError<G>> {
        if self.groups.contains_key(id) {
            Ok(())
        } else {
            Err(NestingError::UnknownGroup(id.clone()))
        }
    }

    /// The kind of an account; `Unknown` if never set.
    #[must_use]
    pub fn kind(&self, person: &P) -> Kind {
        self.kinds.get(person).copied().unwrap_or_default()
    }

    /// Sets (or re-marks) the kind of an account. NOT checked on purpose: a person marked as AI
    /// after joining a human group stays a member that no longer counts (`InForce::KindMismatch`).
    pub fn set_kind(&mut self, person: P, kind: Kind) {
        self.kinds.insert(person, kind);
    }

    /// Adds a direct member. The kind comes from `set_kind` (default `Unknown`).
    ///
    /// # Errors
    /// `UnknownGroup`; `AiNotMember` for an AI account (an AI is never a member).
    pub fn add_member(&mut self, group: &G, person: P) -> Result<(), NestingError<G>> {
        self.known(group)?;
        if self.kind(&person) == Kind::Ai {
            return Err(NestingError::AiNotMember {
                group: group.clone(),
            });
        }
        self.direct.entry(group.clone()).or_default().insert(person);
        Ok(())
    }

    /// Removes a direct member; `true` if there was one.
    pub fn remove_member(&mut self, group: &G, person: &P) -> bool {
        self.direct
            .get_mut(group)
            .is_some_and(|set| set.remove(person))
    }

    /// Direct members of a group, whether or not they count.
    #[must_use]
    pub fn direct_members(&self, group: &G) -> Vec<P> {
        self.direct
            .get(group)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Whether the membership of `person` in `group` counts: an AI account never counts.
    #[must_use]
    pub fn in_force(&self, _group: &G, person: &P) -> InForce {
        if self.kind(person) == Kind::Ai {
            InForce::KindMismatch
        } else {
            InForce::Yes
        }
    }

    /// Changes the sensitive flag.
    ///
    /// # Errors
    /// `UnknownGroup`; `ModeConflict` if an effective edge would then join a sensitive and a
    /// non-sensitive group.
    pub fn set_sensitive(&mut self, group: &G, sensitive: bool) -> Result<(), NestingError<G>> {
        self.known(group)?;
        let mut probe = self.groups.clone();
        if let Some(g) = probe.get_mut(group) {
            g.sensitive = sensitive;
        }
        let arcs: Vec<(G, G)> = self.edges.iter().filter_map(Edge::arc).collect();
        check_sensitive(&probe, &arcs)?;
        self.groups = probe;
        Ok(())
    }
}
