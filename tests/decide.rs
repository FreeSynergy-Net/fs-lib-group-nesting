//! The rules as objects of the decision standard: the conformance kit for every rule, the table
//! rows (a satisfied rule says yes, never nothing), the reason codes and the composition.
//!
//! Pattern: none (test file).

use fs_kernel_decision::kit::{self, Case, Fixture, Options, ReadySuite, RuleId, run};
use fs_kernel_decision::{All, Decide, ProblemKind, Ready, ReasonCode, Ruling, Why};
use fs_lib_group_nesting::{
    AiNotMember, Change, Cleared, Conflict, DepthLimit, Edge, Group, Kind, KnownGroups, Mode,
    NestingError, NestingRules, NoCycle, Proposal, SensitiveFlow, Tree, WithinDepth,
};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

type Err = NestingError<&'static str>;
type Given = Proposal<'static, &'static str, &'static str>;
type T = Tree<&'static str, &'static str>;

/// Groups a, b, c (open), s, t (sensitive); b sits under a (arc b -> a); `bot` is an AI, `ann` a human.
fn world() -> &'static T {
    let mut t: T = Tree::new(Mode::BottomUp);
    for id in ["a", "b", "c"] {
        t.add_group(Group::new(id)).expect("group");
    }
    for id in ["s", "t"] {
        t.add_group(Group::new(id).sensitive()).expect("group");
    }
    t.link(&"b", &"a", Mode::BottomUp).expect("edge");
    t.set_kind("bot", Kind::Ai);
    t.set_kind("ann", Kind::Human);
    Box::leak(Box::new(t))
}

fn ask(change: Change<&'static str, &'static str>) -> Given {
    Proposal::new(world(), change)
}

fn edge(upper: &'static str, lower: &'static str, mode: Mode) -> Edge<&'static str> {
    Edge::new(upper, lower, mode)
}

fn link(upper: &'static str, lower: &'static str, mode: Mode) -> Given {
    ask(Change::Link(edge(upper, lower, mode)))
}

fn member(group: &'static str, person: &'static str) -> Given {
    ask(Change::AddMember { group, person })
}

fn flag(group: &'static str, sensitive: bool) -> Given {
    ask(Change::SetSensitive { group, sensitive })
}

fn yes(given: Given) -> Case<Given, Cleared, Err> {
    Case {
        given,
        promised: Ruling::Yes(Cleared),
    }
}

fn no(given: Given, error: Err) -> Case<Given, Cleared, Err> {
    Case {
        given,
        promised: Ruling::No(error),
    }
}

fn flow(from: &'static str, to: &'static str) -> Err {
    NestingError::ModeConflict(Conflict::SensitiveFlow { from, to })
}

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

struct Bench<R, Y> {
    rule: Ready<R>,
    cases: Vec<Case<Given, Y, Err>>,
    unreadable: Option<Given>,
}

impl<R, Y> Fixture for Bench<R, Y>
where
    R: Decide<Given, Yes = Y, No = Err>,
    Y: Clone + std::fmt::Debug + PartialEq + Send + Sync,
{
    type Given = Given;
    type Yes = Y;
    type No = Err;
    type Rule = Ready<R>;

    fn rule(&self) -> &Self::Rule {
        &self.rule
    }

    fn cases(&self) -> &[Case<Given, Y, Err>] {
        &self.cases
    }

    fn unreadable(&self) -> Option<&Given> {
        self.unreadable.as_ref()
    }

    fn writes(&self) -> usize {
        0
    }
}

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the rules are ready at once"),
    }
}

/// Runs the kit. D9 (not-yet) is always left out by the opt-out of the kit: nothing here reads a
/// fact that may be missing, so no rule ever answers "not yet" (the tree is in memory). D3
/// (fail-closed) runs wherever the rule has an input it must refuse (`unreadable`); a single
/// rule that has none lists D3 in `skip_fail_closed` instead.
fn conforms<R, Y>(rule: R, cases: Vec<Case<Given, Y, Err>>, unreadable: Option<Given>)
where
    R: Decide<Given, Yes = Y, No = Err>,
    Y: Clone + std::fmt::Debug + PartialEq + Send + Sync,
{
    let mut skip = vec![kit::NOT_YET];
    if unreadable.is_none() {
        // A single rule is not fail-closed over a group that does not exist (that is the job of
        // `KnownGroups` and of the composition `NestingRules`, which run D3 below).
        skip.push(kit::FAIL_CLOSED);
    }
    let want = skip.clone();
    let mut bench = Bench {
        rule: Ready(rule),
        cases,
        unreadable,
    };
    let options = Options {
        skip,
        ..Options::default()
    };
    let report = now(run(&ReadySuite, &mut bench, &options));
    assert!(
        report.failures.is_empty(),
        "failed rows: {:?}",
        report.failures
    );
    let skipped: Vec<RuleId> = report.skipped.iter().map(|s| s.rule).collect();
    assert_eq!(skipped.len(), want.len());
    for row in want {
        assert!(skipped.contains(&row));
    }
}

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
fn unknown() -> Given {
    link("y", "z", Mode::BottomUp)
}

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
