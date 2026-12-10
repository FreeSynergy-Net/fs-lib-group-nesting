//! Depth limit: 16 edges pass, 17 do not, in every mode.
//!
//! Pattern: none (test file).
#![allow(clippy::assert_is_empty)]

mod common;
use common::tree;
use fs_lib_group_nesting::{DepthLimit, Group, Mode, NestingError};

const NAMES: [&str; 20] = [
    "g0", "g1", "g2", "g3", "g4", "g5", "g6", "g7", "g8", "g9", "g10", "g11", "g12", "g13", "g14",
    "g15", "g16", "g17", "g18", "g19",
];

fn chain(mode: Mode, edges: usize) -> Result<common::T, NestingError<&'static str>> {
    let mut t = tree(&NAMES[..=edges]);
    for i in 0..edges {
        t.link(&NAMES[i], &NAMES[i + 1], mode)?;
    }
    Ok(t)
}

#[test]
fn limit_is_sixteen_arcs() {
    assert_eq!(DepthLimit::ceiling().get(), 16);
    assert_eq!(DepthLimit::default().get(), 16);
    for mode in [Mode::BottomUp, Mode::TopDown] {
        assert!(chain(mode, 16).is_ok(), "16 arcs in {mode:?}");
        assert_eq!(
            chain(mode, 17).err(),
            Some(NestingError::TooDeep {
                max: DepthLimit::ceiling()
            }),
            "17 arcs in {mode:?}"
        );
    }
}

#[test]
fn single_edges_have_no_arc_and_do_not_count() {
    assert!(
        chain(Mode::Single, 19).is_ok(),
        "a long display chain is fine"
    );
}

#[test]
fn a_profile_may_lower_the_limit_but_not_raise_it() {
    assert_eq!(
        DepthLimit::new(99),
        DepthLimit::ceiling(),
        "cut to the contract ceiling"
    );
    let mut t = tree(&NAMES[..=5]).with_max_depth(DepthLimit::new(3));
    assert_eq!(t.max_depth().get(), 3);
    for i in 0..3 {
        t.link(&NAMES[i], &NAMES[i + 1], Mode::BottomUp).unwrap();
    }
    assert_eq!(
        t.link(&NAMES[3], &NAMES[4], Mode::BottomUp),
        Err(NestingError::TooDeep {
            max: DepthLimit::new(3)
        })
    );
    t.link(&NAMES[3], &NAMES[4], Mode::Single).unwrap();
}

/// Edge `i` joins `NAMES[i]` and `NAMES[i + 1]`; even edges are `BottomUp`, odd ones `TopDown`, so the
/// membership graph is one long chain `g0 -> g1 -> ...` while the tree is only one level deep.
fn zigzag(i: usize) -> (&'static str, &'static str, Mode) {
    if i.is_multiple_of(2) {
        (NAMES[i], NAMES[i + 1], Mode::BottomUp)
    } else {
        (NAMES[i + 1], NAMES[i], Mode::TopDown)
    }
}

#[test]
fn member_chain_is_limited_although_the_tree_is_flat() {
    let mut t = tree(&NAMES[..=17]);
    for i in 0..16_usize {
        let (lower, upper, mode) = zigzag(i);
        t.link(&lower, &upper, mode).unwrap();
    }
    let (lower, upper, mode) = zigzag(16);
    assert_eq!(
        t.link(&lower, &upper, mode),
        Err(NestingError::TooDeep {
            max: DepthLimit::ceiling()
        })
    );
}

#[test]
fn change_mode_is_checked_against_depth() {
    let mut t = tree(&NAMES[..=17]);
    for i in 0..17_usize {
        let (lower, upper, mode) = zigzag(i);
        let mode = if i == 8 { Mode::Single } else { mode };
        t.link(&lower, &upper, mode).unwrap();
    }
    let (lower, upper, mode) = zigzag(8);
    assert_eq!(
        t.change_mode(&lower, &upper, mode),
        Err(NestingError::TooDeep {
            max: DepthLimit::ceiling()
        })
    );
    assert_eq!(t.edges().len(), 17);
}

#[test]
fn adding_a_parent_above_the_top_is_too_deep() {
    let mut t = chain(Mode::BottomUp, 16).unwrap();
    t.add_group(Group::new("extra")).unwrap();
    assert_eq!(
        t.link(&"g16", &"extra", Mode::BottomUp),
        Err(NestingError::TooDeep {
            max: DepthLimit::ceiling()
        })
    );
    t.link(&"g16", &"extra", Mode::Single).unwrap();
}
