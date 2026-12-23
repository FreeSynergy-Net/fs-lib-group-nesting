# Changelog

## Unreleased

## 0.0.3

Working version, only lightly tested, may change. The move-6 wave: the crate now builds against the current kernel line (`fs-kernel-types` 0.2.5, `fs-kernel-decision` and `fs-kernel-registry` 0.8.6), so a module that depends on it no longer holds the old types 0.1.21 in its lock.

- Changed (breaking, pre-V1 working version, only lightly tested, may change): the declared minimum Rust is 1.95 (`rust-version`), the value the 0.8.6 kernel crates require (it said 1.89 before).

## 0.0.2

(v0.0.1 is tagged on the old commit; never retagged): the rules are objects of the decision standard.

- `fs-kernel-decision` 0.6 and `fs-kernel-registry` 0.6 (registry `freesynergy`) are now dependencies (the kit as dev-dependency).
- Each rule is an object implementing `Decide<Proposal>`: `NoCycle`, `WithinDepth`, `SensitiveFlow`, `AiNotMember`; `NestingRules` = `All` of them, yes = `NestingEffect`, nothing is written by deciding. `Tree::link`, `change_mode`, `set_sensitive`, `add_member` ask the rules and write only on yes.
- `NestingError` implements `Why` (kinds conflict / forbidden / not-found, codes `nesting.*`); new variant `Undecided` (fail-closed).
- Breaking: `Depth` is `DepthLimit`; `MAX_NESTING_DEPTH` is gone (the ceiling 16 is a private floor inside `DepthLimit`); `NestingEffect::mode` is an `Option`; `GroupId` also needs `Send + Sync + 'static`, person ids `'static`.

Brought to the rule of the contract `fs-group-directory` (breaking, 0.0.x):

- No AI groups (`Group::ai`, `set_ai`, `HeldBack`, `AiGroupExcluded`, `AiStatusUnknown` gone); an AI account is never a member: `AiNesting` becomes `AiNotMember { group }`.
- Cycle check on the member graph only; a cycle closed by a `Single` edge is allowed; the self edge is `[A, A]` in every mode; path `[u, v, ..., u]`.
- Depth counted on the member graph only (`Single` does not count); the limit is a `Depth` object (`Tree::with_max_depth`), `MAX_NESTING_DEPTH` stays the ceiling; `TooDeep { max: Depth }`.

## 0.0.1

First version.

- Modes `BottomUp`, `TopDown`, `Single`; edges `(upper, lower, mode)`; default mode per tree; reversal into the membership graph.
- Checks: cycles in tree and membership graph (`Cycle { path }`), depth (`MAX_NESTING_DEPTH` = 16 edges, `TooDeep`), sensitive flow in both directions, `AlreadyThere`.
- Effective members with origin (direct / inherited from X via a path / concealed source).
- AI rule: AI accounts only in AI groups, AI groups only as `Single` leaves (`AiNesting`, `AiStatusUnknown`); `InForce::KindMismatch` for stored data that no longer fits; `audit()`.
- Projection onto Kanidm `memberof` and a dry-run mirror plan (`add`, `remove`, findings such as `ForeignNesting`, `AiGroupExcluded`).
- `nesting_effect`: numbers for a consent dialog.
- No dependencies.
