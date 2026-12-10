# fs-lib-group-nesting

Group nesting modes for directories that nest groups in one direction only (Kanidm and similar).

The Kanidm projection (`MirrorPlan`, `mirror_plan`) is a transitional helper in this crate: it moves to the mirroring module of `fs-module-group` and is not part of the rules.

**Standalone.** No dependencies, no async runtime, no knowledge of any product. Group and person ids are generic. Licence: MIT OR Apache-2.0.

## The problem

Kanidm nests groups in one direction: if group **A** is a member of group **B**, everyone in A is also a member of B (via `memberof`) and receives B's rights. This suits organisations where members "count upward": the German volunteer network Helfa works like this, a helper in a local group is automatically part of the regional and the national level.

Many organisations also need the **opposite** direction, and groups that appear in a tree only for orientation. This crate adds both, on top of the native mechanism, without flattening or computing member lists.

## The three modes

Each edge between two groups carries a mode. A tree can have a default mode.

| Mode | Meaning | In Kanidm |
|---|---|---|
| `BottomUp` | Members count upward; the rights of the upper group apply to everyone below (example: Helfa). Kanidm-native. | lower group is in `member` of the upper group |
| `TopDown` | Membership flows down, rights flow up: "Chefs" stand in `member` of "Vizechefs"; Chefs may do what the Vizechefs may do and are also effective members of the Vizechefs (they see the member list and are invited with them). | upper group is in `member` of the lower group (the edge reversed) |
| `Single` | Display only: the group belongs to the tree for orientation. Nothing flows. | not mirrored; Kanidm sees flat groups |

Kanidm's own `memberof` closure does the work (checked against `server/lib/src/plugins/memberof.rs`, v1.12.1: it runs to a fixed point and has no depth limit). Chains of 8 or more levels with uneven depth are covered by this crate's tests; the upstream tests we found go to 4 levels.

## What it checks before anything reaches the directory

1. **No cycles in the member graph.** Mixing `BottomUp` and `TopDown` can create A in B and B in A. The directed member graph is built AFTER reversing the `TopDown` edges; a cycle is `NestingError::Cycle { path }` with `path = [u, v, ..., u]` (of several shortest ways the smallest in id order; a self edge is `[A, A]` in every mode). A cycle in the tree that a `Single` edge closes is allowed ("listed in"): `Single` has no arc, changes no effective member and is never mirrored. Kanidm would accept a member cycle and make every group in it a member of every other.
2. **Depth limit**: at most 16 arcs (the ceiling inside `DepthLimit`, private, no caller can raise it) in a chain of the member graph (`TooDeep`); `Single` edges do not count. The limit a tree applies is a `DepthLimit` handed in (`Tree::with_max_depth`, default the ceiling): a profile may lower it, a higher value is cut to the ceiling.
3. **Sensitive groups stay apart**: no effective edge between a sensitive group (GDPR Art. 9) and a non-sensitive one, in either direction (`ModeConflict(SensitiveFlow)`). `Single` is allowed.
4. **One edge per pair**: a second edge for the same pair, in any mode, is `AlreadyThere`; the way to another mode is `change_mode`. Diamonds are fine; every person counts once per group.

## The AI rule

There are no AI groups, and an AI is never a member of a group (ADR 0091, 0095): the damage of an automated agent spreads faster than people can react, and an AI works only through its own seat. This is the rule of the contract `fs-group-directory`.

- Writing a violation is a typed error: `add_member` for an AI account is `AiNotMember { group }`.
- If the state went wrong without a write (an account re-marked as AI after joining, old data, a restore), the membership stays stored but does not count (`InForce::KindMismatch`); `audit()` and the mirror plan (`LeftOut`) report it.
- Rights of AI accounts, and keeping them away from admin groups, belong to the caller.

## Example

```rust
use fs_lib_group_nesting::{Group, Kind, Mode, Tree};

let mut tree: Tree<&str, &str> = Tree::new(Mode::BottomUp);
for id in ["chefs", "vize"] {
    tree.add_group(Group::new(id))?;
}
tree.set_kind("carla", Kind::Human);
tree.add_member(&"chefs", "carla")?;

// "Chefs" stand in `member` of "Vizechefs": TopDown, the edge is reversed.
tree.link(&"vize", &"chefs", Mode::TopDown)?;
assert_eq!(tree.effective_members(&"vize")[0].person, "carla");

// What would Kanidm get? (a dry run against the current directory state)
let plan = tree.mirror_plan(&[], &[]);
assert_eq!(plan.add[0].member, "chefs");
assert_eq!(plan.add[0].of, "vize");
# Ok::<(), fs_lib_group_nesting::NestingError<&str>>(())
```

`mirror_plan(current, managed)` compares the wanted edges with the directory: it lists edges to add, edges to remove (only those the caller wrote itself, `managed`) and findings. An edge somebody made by hand in the directory is `ForeignNesting`, never removed silently.

## Limits

- It is a rule engine over small in-memory trees (hundreds of groups). It stores nothing and talks to no directory.
- It projects group-in-group edges only. Person memberships come from `effective_members`.
- Rights are not modelled: the crate says who is an effective member where; what a group may do is up to the caller.
- Consent of the groups' managers (one side asks, the other approves; an AI never approves) is enforced by the caller before `link`.
- The AI marking protects only against honest AI accounts.

## Made with AI help, said openly

Claude (Anthropic) took part in writing this crate. The commits carry a `Co-Authored-By` footer. Reviewed by a second AI model; a human merges and releases.

## Relation to FreeSynergy

[FreeSynergy](https://github.com/FreeSynergy) is a family of free programs that keep your data yours. Its groups program (`fs-groups`) uses this crate for nesting; the crate itself knows nothing about FreeSynergy. Anyone who wants top-down or display-only trees on top of Kanidm can use it.
