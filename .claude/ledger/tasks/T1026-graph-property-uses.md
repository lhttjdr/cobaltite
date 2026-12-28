---
id: T1026
title: Graph: uses through SELF::N, a subscripted object, and the statements of GETTER and SETTER
short: 图：属性读写遗漏与多报
state: blocked
priority: high
size: S
estimate_h: 3
actual_min: 14
owner: runtime-engineer
worktree: ../koopa-rs-t1026-graph-members
branch: t1026-graph-members
depends: [T1019]
claims: [crates/cobaltite-graph, crates/cobaltite-semantics (resolve.rs, uses.rs, flow.rs)]
progress: 75
batch: 294
---

## Brief

Found by T1019: SELF::N has no USES, neither read nor write (DFL-524); MOVE 3 TO T(1)::E(2) reports a write of T also (DFL-525); the statements of GETTER and SETTER are only told, not in the flow. Correct all three; rows first.

## Cases

Rows DFL-518, 524 to 538 and 540 to 543 of design/cases/dataflow.tsv. Written before the code: all but 543 (COMPUTE), which was added when the old binary gave `any` for the target of a COMPUTE. No row 539: its program does not parse (see Notes).

## Log

- Old binary (main of 00:53): `SELF::N` has no USES; `T(1)::E(2)` gives a use of T as of E, `any` after COMPUTE; `SET OB::P TO 5` writes OB; statements after GETTER have no USES unless it has a PROCEDURE DIVISION of its own.
- Old binary, `check`: for `E(I 2)` the remarks which the test names_after_a_group_hrlhlhclanu045f001 expects; for `T(I)::E(2)` others (DAT003 for F missing, T named instead of E, nothing after COMPUTE).
- New code: only the syntax check of rustfmt. Not compiled, no test run.

## Time

- 2026-12-29 07:42 → 2026-12-29 07:56 runtime-engineer

## Result

Waits for a machine; after T1010, T0981 and T1019, on whose tree it lies (staged there, T1026 unstaged). Patch: /tmp/claude-1000/s/124976812947/scratchpad/t1026/t1026.patch, after the three of T1019. Never compiled.

- resolve.rs `member_of_self`: SELF::N, SELF::G::X, SELF::"N" are items of the object; methods and properties of that name go first; not found with WITH DATA unknown: `inherited-data`.
- uses.rs: names before the last `::` are no uses (objects: read); subscripts and arguments after `::` read, BY REFERENCE and OUTPUT `any`; target of COMPUTE with `::` written.
- flow.rs: GETTER and SETTER are entries of their own. The reason `accessor` of T1019 is gone again.
- again.rs: `SELF::N` is an invocation unless it is resolved to an item.

To run:

- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-graph -p cobaltite-lint`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test check_for --test lint --test with_data --test analyze_sources --test calls`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`
- `cargo test --locked --no-fail-fast -p cobaltite-interp --test objects`, `-p cobaltite-java` (it reads the uses)
- `cargo check --locked --workspace --tests`, then `tools/dev/precheck.sh` on the committed branch.

Affected: no program runs otherwise. Remarks of `check` and `lint` change for Micro Focus: `T(1)::E(2)` as `E(1 2)` (new DAT001, DAT003), statements after GETTER and SETTER (new DAT001, DAT003), SELF::N (no DAT010). docs/using/unused-values.md (en, zh, ja), its programs run by unused_values_as_the_guide_tells.

## Notes for others

- Parser, valid by GUID-DC9A6B61 as far as I read it: a SETTER after a GETTER with its own PROCEDURE DIVISION is taken for a paragraph name, "Incomplete parse".
- Parser: `ACCEPT T(1)::E(2) FROM DATE`, `INSPECT K TALLYING T(1)::E(2) FOR ...`, `MULTIPLY K BY T(1)::E(2)`, `DIVIDE K INTO T(1)::E(2) GIVING ...` and `READ F INTO T(1)::E(2)` do not parse ("Incomplete parse"); with `E(1 2)` they are ordinary. Not looked up in the manual.
- `check` says "N OF DFL540 is not defined" for `DFL540::N`, an item STATIC of the class, and it has no USES (row DFL-540, `defect`). `SET TYPE C::N TO 5`: "TYPE is not defined" and "N OF C is not defined".
