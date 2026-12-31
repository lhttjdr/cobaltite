---
id: T1242
title: "A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics"
short: "下标里的部分引用被当成字段本身的：另外 15 处"
state: doing
priority: high
size: S
estimate_h: 3
depends: [T1196]
claims: [crates/cobaltite-semantics/src/{syntax,types,prototypes,calls,given,uses,texts,resolve}.rs, design/own-part.md, design/cases/own-part.tsv]
branch: t1242-own-part
worktree: ../koopa-rs-t1242-own-part
progress: 70
batch: 303
updated: 2026-12-31 13:02
---

## Brief

Found by grep in T1196 (list in its task file), none tried. Table: each place x form x reader (check, lint, graph, run, compiled, Java). One function for the question.

## Log
- 2026-12-30 15:08 task-investigator: study written: studies/T1242.md, selfcheck/T1242-points.md, T1242-matrix.tsv (169 lines, 54 programs in 3 dialects). types.rs:536 makes run, compiled and Java refuse valid programs (ADD 1 TO T (FUNCTION NUMVAL (P (1:1)))) in MF, IBM and GC; 10 more places give false or lost findings, 5 have no effect. Estimate 3 h in two slices, after T1196.
- 2026-12-30 16:13 feasibility-checker and internal-designer: study checked and passed; design written: design/own-part.md, rows OWP-001 to 058 (52 rows), matrix 233 lines. Found beside the study: RETURNING of a prototype, a CALL by the header of a program (prototypes/called_as.rs), the function in texts.rs:459. Every refused program gives the expected value with cobc 3.2.

- 2026-12-30 16:13 internal-designer: design handed in, 61cc65370; docs tests green. No product code.

- 2026-12-30 16:56 internal-designer: review 1 answered, 3f72cf66e: 82 rows; every statement with an operand x kind of item x dialect tried (3,939 cells), a row for each which differs; the forms which newly stop or are newly told are listed with what to do.

- 2026-12-30 17:30 runtime-engineer: code written from 3f72cf66e, staged and not committed, as nothing ran; cargo check of cobaltite-semantics and cobaltite-cli without warning; docs, manual pages and design_cases green. Progress: code, tests, docs of all 82 rows; the unit test is left.

- 2026-12-30 18:06 runtime-engineer: review 1 answered: is_number by own_below (OWP-092), routines by size (OWP-093, 094), decimals and bytes (OWP-095), guide and page corrected. Patch against the state merged into b303try: ~/.cobaltite/scratch-moved/T1242/code/round1.patch. cargo check without warning, docs tests green, no test run.

- 2026-12-31 13:20 runtime-engineer: merged origin/main 118f80ca7 (main newer than next d1f24ca23); conflicts resolved (syntax/calls/tests/docs). Pool: semantics, interp prototypes, graph, check_for, library_routines, manual_pages green; own_part_cases and own_part_checks fail only owp-036-start: length_of_part split the part text at the first colon, inside FUNCTION NUMVAL (P (1:1)); now reads the two arithmeticExpression children (prototypes.rs).

## Time
- 2026-12-31 13:02 → (open) runtime-engineer
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
- 2026-12-30 15:09 → 2026-12-30 16:13 feasibility-checker, internal-designer (T1242 and T1203 together; paused about 40 minutes)
- 2026-12-30 16:27 → 2026-12-30 16:56 internal-designer (T1242 and T1203 together)
- 2026-12-30 16:58 → 2026-12-30 17:30 runtime-engineer (T1242 and T1203 together)
- 2026-12-30 17:59 → 2026-12-30 18:06 runtime-engineer (T1242 and T1203 together)

- 2026-12-31 13:02 runtime-engineer: resume code loop; commit staged tree, merge origin/main 118f80ca7 (contains 7422a14af), run tests in pool.

## Where it stands
- committed: 988dba0fb code; e085c37f8 merge origin/main 118f80ca7; worktree clean.
- docs tests green locally; pool tests running (own_part, semantics, lint, graph, manual_pages).
- next: fix failures, precheck, proof, gate, Result.

## Result

Staged in the worktree (24 files), not committed: no test has run with the change. Self-check: `selfcheck/T1242-code.tsv`.

- Code: `own_below`, `own_part`, `has_part`, `is_within_operand` in `syntax.rs`; the places of the page in types, prototypes, calls, given, uses, texts, resolve.
- Tests: `own_part_cases.txt` (124 programs, three ways), `own_part_checks.txt` (74, check and lint, analyze for OWP-047 and 048), `own_part_pairs.tsv` (101 statements x 13 kinds x 3 dialects), `sql_put_together`, two unit tests in `syntax.rs`, two tests of the guide.
- Expected values: from the rows; the plain form gives them on main.
- Design page: the tests of OWP-011 to 058 stand in `lint.rs` instead of `types.rs` and `calls.rs`; `qualifiedSubscript` and `plainSubscript` never stand in a tree.

Command for tomorrow (then commit, then `tools/dev/precheck.sh 041bf5e0a` once):

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1242-own-part 'cargo test --locked --no-fail-fast -p cobaltite-semantics; cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_prototypes --test micro_focus_conventions; cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --exact own_part_cases; cargo test --locked --no-fail-fast -p cobaltite-cli --test lint; cargo test --locked --no-fail-fast -p cobaltite-cli --test graph_cases --test graph --test semantics --test check_for --test library_routines'
```
