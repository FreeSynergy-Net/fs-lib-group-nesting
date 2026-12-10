//! Unknown groups: the rule `KnownGroups` and the composition are fail-closed by themselves.
//!
//! Pattern: none (test file).

mod common;
use common::rulebench::{Err, Given, conforms, flag, link, member, no, unknown, yes};
use fs_kernel_decision::kit::Case;
use fs_kernel_decision::{Decide, Ruling};
use fs_lib_group_nesting::{Cleared, DepthLimit, KnownGroups, Mode, NestingError, NestingRules};

fn cases_known() -> Vec<Case<Given, Cleared, Err>> {
    vec![
        no(
            link("a", "zz", Mode::BottomUp),
            NestingError::UnknownGroup("zz"),
        ),
        no(member("zz", "ann"), NestingError::UnknownGroup("zz")),
        no(flag("zz", true), NestingError::UnknownGroup("zz")),
        yes(link("a", "c", Mode::BottomUp)),
        yes(member("a", "ann")),
    ]
}

/// Two groups that are not in the tree: the input a fail-closed rule must never say yes to.
#[test]
fn known_groups_keeps_the_standard() {
    conforms(KnownGroups, cases_known(), Some(unknown()));
}

#[test]
fn the_standard_rules_together_are_fail_closed() {
    let rules: NestingRules<&'static str, &'static str> =
        NestingRules::standard(DepthLimit::ceiling());
    let cases = vec![
        Case {
            given: member("zz", "ann"),
            promised: Ruling::No(NestingError::UnknownGroup("zz")),
        },
        Case {
            given: link("y", "z", Mode::BottomUp),
            promised: Ruling::No(NestingError::UnknownGroup("z")),
        },
    ];
    conforms(rules, cases, Some(unknown()));
}

#[test]
fn unknown_groups_are_refused_by_the_verdict_itself() {
    let rules: NestingRules<&'static str, &'static str> =
        NestingRules::standard(DepthLimit::ceiling());
    let two = rules.decide(&link("y", "z", Mode::BottomUp));
    assert_eq!(two, Ruling::No(NestingError::UnknownGroup("z")));
    let to_unknown = rules.decide(&member("zz", "ann"));
    assert_eq!(to_unknown, Ruling::No(NestingError::UnknownGroup("zz")));
}
