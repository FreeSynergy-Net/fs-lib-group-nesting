//! `NestingError` as the "no" of the decision standard.
//!
//! Pattern: Strategy (the standard's `Why`) - the error answers for itself what kind of problem it
//! is and which stable code it has; the one `match` stands in `problem`.

use crate::error::{Conflict, NestingError};
use crate::kinds::{ConflictKind, ForbiddenKind, NotFoundKind};
use fs_kernel_decision::{ProblemKind, ReasonCode, Why};
use std::fmt::Debug;

const CYCLE: ReasonCode = ReasonCode::fixed("nesting.cycle");
const TOO_DEEP: ReasonCode = ReasonCode::fixed("nesting.too-deep");
const SENSITIVE_FLOW: ReasonCode = ReasonCode::fixed("nesting.sensitive-flow");
const AI_NOT_MEMBER: ReasonCode = ReasonCode::fixed("nesting.ai-not-member");
const UNKNOWN_GROUP: ReasonCode = ReasonCode::fixed("nesting.unknown-group");
const DUPLICATE_GROUP: ReasonCode = ReasonCode::fixed("nesting.duplicate-group");
const ALREADY_THERE: ReasonCode = ReasonCode::fixed("nesting.already-there");
const NOT_LINKED: ReasonCode = ReasonCode::fixed("nesting.not-linked");
const UNDECIDED: ReasonCode = ReasonCode::fixed("nesting.undecided");

impl<G> NestingError<G> {
    /// THE one place that says what each error is: its kind and its code.
    fn problem(&self) -> (&'static dyn ProblemKind, ReasonCode) {
        match self {
            Self::Cycle { .. } => (&ConflictKind, CYCLE),
            Self::TooDeep { .. } => (&ConflictKind, TOO_DEEP),
            Self::ModeConflict(Conflict::SensitiveFlow { .. }) => (&ConflictKind, SENSITIVE_FLOW),
            Self::DuplicateGroup(_) => (&ConflictKind, DUPLICATE_GROUP),
            Self::AlreadyThere { .. } => (&ConflictKind, ALREADY_THERE),
            Self::AiNotMember { .. } => (&ForbiddenKind, AI_NOT_MEMBER),
            Self::Undecided => (&ForbiddenKind, UNDECIDED),
            Self::UnknownGroup(_) => (&NotFoundKind, UNKNOWN_GROUP),
            Self::NotLinked { .. } => (&NotFoundKind, NOT_LINKED),
        }
    }
}

impl<G: Debug + Send + Sync> Why for NestingError<G> {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.problem().0
    }

    fn code(&self) -> ReasonCode {
        self.problem().1
    }
}
