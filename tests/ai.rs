//! The AI rule of the contract (ADR 0091, 0095): there are no AI groups, an AI is never a member.
//!
//! Pattern: none (test file).
#![allow(clippy::assert_is_empty)]

mod common;
use common::{human, people, tree};
use fs_lib_group_nesting::{
    Finding, Group, InForce, Kind, MirrorFinding, Mode, NestingError, Tree,
};

#[test]
fn an_ai_account_never_joins_a_group() {
    let mut t = tree(&["team"]);
    t.set_kind("bot", Kind::Ai);
    assert_eq!(
        t.add_member(&"team", "bot"),
        Err(NestingError::AiNotMember { group: "team" })
    );
    assert!(t.direct_members(&"team").is_empty());
    t.add_member(&"team", "who").unwrap();
    assert!(
        t.direct_members(&"team").contains(&"who"),
        "unknown counts like a human until it is marked"
    );
}

#[test]
fn a_group_has_no_ai_flag_so_every_group_nests_by_the_same_rules() {
    let mut t = tree(&["bots", "all"]);
    for m in [Mode::BottomUp, Mode::TopDown, Mode::Single] {
        let mut u = t.clone();
        u.link(&"bots", &"all", m).unwrap();
    }
    t.link(&"all", &"bots", Mode::BottomUp).unwrap();
}

#[test]
fn re_marking_after_joining_does_not_count() {
    let mut t = tree(&["team", "top"]);
    human(&mut t, "team", "anna");
    t.link(&"team", &"top", Mode::BottomUp).unwrap();
    assert_eq!(people(&t, "top"), ["anna"]);
    t.set_kind("anna", Kind::Ai); // marked as AI afterwards
    assert_eq!(t.in_force(&"team", &"anna"), InForce::KindMismatch);
    assert!(people(&t, "team").is_empty() && people(&t, "top").is_empty());
    assert_eq!(t.direct_members(&"team"), ["anna"], "stays stored");
    assert_eq!(
        t.audit(),
        [Finding::KindMismatch {
            group: "team",
            person: "anna"
        }]
    );
    let plan = t.mirror_plan(&[], &[]);
    assert!(plan.findings.contains(&MirrorFinding::LeftOut {
        group: "team",
        person: "anna"
    }));
}

#[test]
fn restore_of_old_data_with_an_ai_member_counts_nothing_and_does_not_fail() {
    let t: common::T = Tree::from_parts(
        Mode::BottomUp,
        vec![Group::new("team")],
        vec![],
        vec![("bot", Kind::Ai), ("anna", Kind::Human)],
        vec![("team", "bot"), ("team", "anna")],
    );
    assert_eq!(people(&t, "team"), ["anna"]);
    assert_eq!(t.audit().len(), 1);
    assert_eq!(t.mirror_plan(&[], &[]).findings.len(), 1, "one LeftOut");
}
