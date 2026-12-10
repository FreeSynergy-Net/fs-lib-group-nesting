# Open work – fs-lib-group-nesting

These are the open items for this repo, moved here from the central checklist on 10.12.2026.

- [ ] 10.12. K2: rename `InForce::KindMismatch`; drop the unused `_group` parameter of `in_force` (tree.rs:161)
- [ ] 10.12. K3: fix the old repository URL and description in Cargo.toml:8-9
- [ ] 10.12. the lib should later implement a shared groups-interface trait (the crate implements no trait of the standard yet); rename to fs-lib-group-nesting is done on unreviewed/nesting-rename
- [ ] 10.12. unreviewed/nesting-decide (e64e9ac): tag v0.0.2 only after review; .cargo/config.toml (registry freesynergy) was added to the repo
- [ ] 10.12. NestingEffect still carries numbers only; the spec "who becomes effective member, with origin" needs a follow-up (names only for a viewer who may read them)
- [ ] 10.12. kit rows D3 (fail-closed) and D9 (not-yet) are opted out via Options::skip in tests/decide.rs (rules read only the in-memory tree, never answer not-yet); revisit if the kit gets a "never not-yet" declaration
- [ ] 10.12. `Change::SetSensitive { sensitive: bool }` is a bare bool with meaning; make it an object (e.g. a Sensitivity value) when the file is next touched
- [ ] 10.12. ancestors/descendants over the tree edges (all modes, readable filter) and a forward `groups_of(person)` search are missing; the module walks the edges itself (query_nest.rs, 15 lines) and computes groups_of per group (O(groups x graph))
- [ ] 10.12. add a test for `nesting.undecided` (code is in the table but in no test file) when the crate is next touched
