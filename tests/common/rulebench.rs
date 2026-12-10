//! Shared objects of the decision tests: the world, the proposal makers and the kit bench.
//!
//! Pattern: none (test helper).

use fs_kernel_decision::kit::{self, Case, Fixture, Options, ReadySuite, RuleId, run};
use fs_kernel_decision::{Decide, Ready, Ruling};
use fs_lib_group_nesting::{
    Change, Cleared, Conflict, Edge, Group, Kind, Mode, NestingError, Proposal, Tree,
};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

pub type Err = NestingError<&'static str>;
pub type Given = Proposal<'static, &'static str, &'static str>;
pub type T = Tree<&'static str, &'static str>;

/// Groups a, b, c (open), s, t (sensitive); b sits under a (arc b -> a); `bot` is an AI, `ann` a human.
pub fn world() -> &'static T {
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

pub fn ask(change: Change<&'static str, &'static str>) -> Given {
    Proposal::new(world(), change)
}

pub fn edge(upper: &'static str, lower: &'static str, mode: Mode) -> Edge<&'static str> {
    Edge::new(upper, lower, mode)
}

pub fn link(upper: &'static str, lower: &'static str, mode: Mode) -> Given {
    ask(Change::Link(edge(upper, lower, mode)))
}

pub fn member(group: &'static str, person: &'static str) -> Given {
    ask(Change::AddMember { group, person })
}

pub fn flag(group: &'static str, sensitive: bool) -> Given {
    ask(Change::SetSensitive { group, sensitive })
}

pub fn yes(given: Given) -> Case<Given, Cleared, Err> {
    Case {
        given,
        promised: Ruling::Yes(Cleared),
    }
}

pub fn no(given: Given, error: Err) -> Case<Given, Cleared, Err> {
    Case {
        given,
        promised: Ruling::No(error),
    }
}

pub fn flow(from: &'static str, to: &'static str) -> Err {
    NestingError::ModeConflict(Conflict::SensitiveFlow { from, to })
}

pub struct Bench<R, Y> {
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

pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the rules are ready at once"),
    }
}

/// Runs the kit. D9 (not-yet) is always left out by the opt-out of the kit: nothing here reads a
/// fact that may be missing, so no rule ever answers "not yet" (the tree is in memory). D3
/// (fail-closed) runs wherever the rule has an input it must refuse (`unreadable`); a single
/// rule that has none lists D3 in `skip_fail_closed` instead.
pub fn conforms<R, Y>(rule: R, cases: Vec<Case<Given, Y, Err>>, unreadable: Option<Given>)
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

pub fn unknown() -> Given {
    link("y", "z", Mode::BottomUp)
}
