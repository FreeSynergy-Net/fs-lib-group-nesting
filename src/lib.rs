//! Group nesting modes on top of a flat or Kanidm-style directory.
//!
//! Each edge between two groups has a [`Mode`]: `BottomUp` (members count upward, Kanidm's native
//! behaviour), `TopDown` (the reversed edge: membership flows down, rights flow up) or `Single`
//! (display only). The crate checks a tree before anything is written (cycles after reversing the
//! edges on the member graph, depth, sensitive groups; an AI account is never a member), computes effective members with their origin and
//! projects the tree onto Kanidm `memberof` as a dry-run plan.
//!
//! The rules are objects of the decision standard `fs-kernel-decision` (`Decide` over a `Proposal`,
//! composed with `All`); the error is their "no" (`Why`). There is no async runtime and no knowledge of
//! any product: group and person ids are generic.
//!
//! Pattern: Facade (the public surface re-exports the parts; no logic here).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod audit;
mod change;
mod depth;
mod edges;
mod effect;
mod error;
mod graph;
mod group;
mod kinds;
mod members;
mod mode;
mod projection;
mod rule_ai;
mod rule_cycle;
mod rule_depth;
mod rule_known;
mod rule_sensitive;
mod rules;
mod tree;
mod why;

pub use audit::Finding;
pub use change::{Change, Proposal};
pub use depth::DepthLimit;
pub use effect::NestingEffect;
pub use error::{Conflict, NestingError};
pub use group::{Group, GroupId, InForce, Kind};
pub use kinds::{ConflictKind, ForbiddenKind, NotFoundKind};
pub use members::{EffectiveMember, Inherited};
pub use mode::{Edge, Mode};
pub use projection::{MemberOf, MirrorFinding, MirrorPlan};
pub use rule_ai::AiNotMember;
pub use rule_cycle::NoCycle;
pub use rule_depth::WithinDepth;
pub use rule_known::KnownGroups;
pub use rule_sensitive::SensitiveFlow;
pub use rules::{Cleared, NestingRules};
pub use tree::Tree;

/// Makes `cargo test` run the code example of the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
