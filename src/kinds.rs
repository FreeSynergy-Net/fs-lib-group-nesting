//! The kinds of problem a refused nesting change can be.
//!
//! Pattern: Strategy in a Registry (as the standard's `ProblemKind`) - one small object per kind,
//! a new kind is a new object.

use fs_kernel_decision::{ProblemKind, Status};
use fs_kernel_registry::Keyed;

/// Pattern: Strategy - the change collides with what is there (409): cycle, depth, sensitive flow,
/// a pair or group that exists.
pub struct ConflictKind;

impl Keyed for ConflictKind {
    fn key(&self) -> &'static str {
        "conflict"
    }
}

impl ProblemKind for ConflictKind {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(409);
        STATUS
    }
}

/// Pattern: Strategy - the change is never allowed, whoever asks (403): an AI account as a member.
pub struct ForbiddenKind;

impl Keyed for ForbiddenKind {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for ForbiddenKind {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// Pattern: Strategy - a group or edge that is not there (404).
pub struct NotFoundKind;

impl Keyed for NotFoundKind {
    fn key(&self) -> &'static str {
        "not-found"
    }
}

impl ProblemKind for NotFoundKind {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(404);
        STATUS
    }
}
