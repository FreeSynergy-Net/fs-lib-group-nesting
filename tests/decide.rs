//! The table rows (a satisfied rule says yes, never nothing), the composition and the reason codes.
//!
//! Pattern: none (test file).

mod common;
use common::rulebench::{Err, flow, link, world};
use fs_kernel_decision::{All, Decide, ProblemKind, ReasonCode, Ruling, Why};
use fs_lib_group_nesting::{Cleared, DepthLimit, Mode, NestingError, NestingRules, SensitiveFlow};

#[test]
fn a_satisfied_rule_is_yes_never_nothing_and_the_and_grants() {
    // SensitiveFlow on a Single edge: no arc, so nothing against it. An AND with a "nothing" would grant nothing.
    let single = link("a", "s", Mode::Single);
    assert_eq!(SensitiveFlow.decide(&single), Ruling::Yes(Cleared));
    let all = All::of(vec![SensitiveFlow]).expect("a list");
    assert!(all.decide(&single).granted().is_some());
}

#[test]
fn the_standard_rules_decide_as_one_and_say_yes_with_the_effect() {
    let rules: NestingRules<&str, &str> = NestingRules::standard(DepthLimit::ceiling());
    let ruling = rules.decide(&link("a", "c", Mode::BottomUp));
    let Ruling::Yes(effect) = ruling else {
        panic!("expected yes, got {ruling:?}");
    };
    assert_eq!(effect.mode, Some(Mode::BottomUp));
    // The first refusal in the fixed order: cycle before the depth limit.
    let tight: NestingRules<&str, &str> = NestingRules::standard(DepthLimit::new(0));
    assert_eq!(
        tight.decide(&link("b", "a", Mode::BottomUp)),
        Ruling::No(NestingError::Cycle {
            path: vec!["a", "b", "a"]
        })
    );
    // Deciding writes nothing.
    assert_eq!(world().edges().len(), 1);
}

#[test]
fn every_refusal_has_its_kind_and_code() {
    let code = |e: Err| (e.kind().key_word(), e.code().to_string());
    let table: Vec<(Err, &str, &str)> = vec![
        (
            NestingError::Cycle { path: vec![] },
            "conflict",
            "nesting.cycle",
        ),
        (
            NestingError::TooDeep {
                max: DepthLimit::ceiling(),
            },
            "conflict",
            "nesting.too-deep",
        ),
        (flow("a", "b"), "conflict", "nesting.sensitive-flow"),
        (
            NestingError::AlreadyThere {
                upper: "a",
                lower: "b",
            },
            "conflict",
            "nesting.already-there",
        ),
        (
            NestingError::DuplicateGroup("a"),
            "conflict",
            "nesting.duplicate-group",
        ),
        (
            NestingError::AiNotMember { group: "a" },
            "forbidden",
            "nesting.ai-not-member",
        ),
        (
            NestingError::UnknownGroup("a"),
            "not-found",
            "nesting.unknown-group",
        ),
        (
            NestingError::NotLinked {
                upper: "a",
                lower: "b",
            },
            "not-found",
            "nesting.not-linked",
        ),
    ];
    for (error, kind, reason) in table {
        assert_eq!(code(error), (kind.to_owned(), reason.to_owned()));
    }
    assert_eq!(
        ReasonCode::fixed("nesting.cycle").to_string(),
        "nesting.cycle"
    );
}

/// The key of a problem kind, as the registry names it.
trait KeyWord {
    fn key_word(&self) -> String;
}

impl KeyWord for dyn ProblemKind {
    fn key_word(&self) -> String {
        self.key().to_owned()
    }
}
