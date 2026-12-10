//! The conformance kit run by each single rule of nesting (cycle, depth, sensitive flow, AI).
//!
//! Pattern: none (test file).

mod common;
use common::rulebench::{Err, Given, conforms, flag, flow, link, member, no, yes};
use fs_kernel_decision::kit::Case;
use fs_lib_group_nesting::{
    AiNotMember, Cleared, DepthLimit, Mode, NestingError, NoCycle, SensitiveFlow, WithinDepth,
};

fn cases_cycle() -> Vec<Case<Given, Cleared, Err>> {
    vec![
        no(
            link("b", "a", Mode::BottomUp),
            NestingError::Cycle {
                path: vec!["a", "b", "a"],
            },
        ),
        no(
            link("c", "c", Mode::Single),
            NestingError::Cycle {
                path: vec!["c", "c"],
            },
        ),
        yes(link("a", "c", Mode::BottomUp)),
        // A Single edge has no arc and closes no cycle: yes, never nothing.
        yes(link("b", "a", Mode::Single)),
        yes(member("a", "ann")),
        yes(flag("a", true)),
    ]
}

fn cases_depth() -> Vec<Case<Given, Cleared, Err>> {
    vec![
        no(
            link("b", "c", Mode::BottomUp),
            NestingError::TooDeep {
                max: DepthLimit::new(1),
            },
        ),
        yes(link("a", "c", Mode::BottomUp)),
        yes(link("b", "c", Mode::Single)),
        yes(member("a", "ann")),
    ]
}

fn cases_sensitive() -> Vec<Case<Given, Cleared, Err>> {
    vec![
        no(link("a", "s", Mode::BottomUp), flow("s", "a")),
        no(link("s", "a", Mode::TopDown), flow("s", "a")),
        no(flag("b", true), flow("b", "a")),
        // The pitfall: a rule that is satisfied (here: no arc) says yes, never nothing.
        yes(link("a", "s", Mode::Single)),
        yes(link("t", "s", Mode::BottomUp)),
        yes(flag("c", true)),
        yes(member("a", "ann")),
    ]
}

fn cases_ai() -> Vec<Case<Given, Cleared, Err>> {
    vec![
        no(member("a", "bot"), NestingError::AiNotMember { group: "a" }),
        yes(member("a", "ann")),
        yes(member("a", "stranger")),
        yes(link("a", "c", Mode::BottomUp)),
    ]
}

#[test]
fn no_cycle_keeps_the_standard() {
    conforms(NoCycle, cases_cycle(), None);
}

#[test]
fn within_depth_keeps_the_standard() {
    conforms(WithinDepth::new(DepthLimit::new(1)), cases_depth(), None);
}

#[test]
fn sensitive_flow_keeps_the_standard() {
    conforms(SensitiveFlow, cases_sensitive(), None);
}

#[test]
fn ai_not_member_keeps_the_standard() {
    conforms(AiNotMember, cases_ai(), None);
}
