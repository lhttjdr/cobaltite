---
id: T1203
title: "Micro Focus: a contained program with RETURNING is refused"
short: "Micro Focus：内含程序带 RETURNING 被拒绝"
state: doing
priority: high
size: S
estimate_h: 2.5
depends: []
claims: [crates/cobaltite-semantics/src/{calls,uses,prototypes}.rs, crates/cobaltite-graph/src/again.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-java/tests/micro_focus.rs, design/calls.md, design/cases/calls.tsv]
branch: t1203-returning
worktree: ../koopa-rs-t1203-returning
progress: 65
batch: 303
updated: 2026-12-31 13:20
---

## Brief

Valid code refused: crates/cobaltite-ir/src/calls.rs:572; HRLHLHDPF602, HRLHLHPDF403. Found by the study of T1145. run, compiled, Java; the graph, check and lint.

## Log
- 2026-12-30 15:08 task-investigator: study written: studies/T1203.md, selfcheck/T1203-points.md, T1203-matrix.tsv (119 lines, 115 programs). One condition refuses it (ir/calls.rs:571); run and compiled are shown right by a stand-in (call convention 1024), Java by reading. New: USING or RETURNING of a GLOBAL LINKAGE item of the container panics in every dialect (semantics/calls.rs:1173, 1908). Estimate 2.5 h in two slices.
- 2026-12-30 16:13 feasibility-checker and internal-designer: study checked and passed; design written: design/calls.md 'Programs within another one', rows CALLS-1500 to 1509 (slice 1, crash) and 1520 to 1545 (slice 2, rule). The crash comes with every GLOBAL item of the container, also WORKING-STORAGE and FD. Java of slice 2 is by reading: first thing in its code.

- 2026-12-30 16:13 internal-designer: design handed in, f84d2c9df; docs tests green. No product code.

- 2026-12-30 16:56 internal-designer: review 1 answered, b3b1a467f: CALLS-150 to 159 restored (my script had dropped them by a prefix); crash for all dialects and header forms; GnuCOBOL as defect with the measurement; check and graph tell that the effect is not known.

- 2026-12-30 17:52 runtime-engineer: code written from b3b1a467f with B1 to B5, staged and not committed, as nothing ran; cargo check of cobaltite-semantics, cobaltite-java and cobaltite-cli without warning; docs, manual pages and design_cases green. Progress: code, tests, docs of all 51 rows; the unit test is left, Java of slice 2 first.

- 2026-12-31 13:20 runtime-engineer: merged origin/main (7422a14af, batch 305) into t1203-returning; conflicts resolved (main already has most of the patch via join/T1187, kept main's newer code, our diffs left in graph/calls.rs args loop, ir, uses, ids, tests, docs); c1925dea6.
- 2026-12-30 18:06 runtime-engineer: review 1 answered: words of `parameter`, RETURNING of an item below level 01 (CALLS-1551), the graph of one program. Patch against the state merged into b303try: ~/.cobaltite/scratch-moved/T1203/code/round1.patch. cargo check without warning, docs tests green, no test run.
- 2026-12-31 13:32 runtime-engineer: squashed branch onto 118f80ca7 (merge of origin/main at 7422a14af/118f80ca7 into t1203): one commit 794f0fb42. Tests in pool: contained_cases 96 programs ok, cobaltite-java (micro_focus, files_and_calls, nested_and_shared, recursion) ok, cobaltite-semantics ok, interp prototypes/conventions ok, cli lib analyze ok, lint/graph/graph_cases/graph_warnings/analyze_output/analyze_sources/semantics/check_for/library_routines/json ok; lint parameters_which_are_items_of_another_program fixed for main's check --json --for run and green in run 2. Precheck on 794f0fb42 against 118f80ca7: commit/text/check/clippy/rules/results ok; tests step (full three_ways, triggered by selection.rs) running.

## Where it stands
- Committed 794f0fb42 on t1203-returning (base 118f80ca7); working tree clean.
- Tests green (tests.log); precheck tests step running; then precheck.log, Result, gate.py submit code.

## Time
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
- 2026-12-30 15:09 → 2026-12-30 16:13 feasibility-checker, internal-designer (T1242 and T1203 together; paused about 40 minutes)
- 2026-12-30 16:27 → 2026-12-30 16:56 internal-designer (T1242 and T1203 together)
- 2026-12-30 17:30 → 2026-12-30 17:52 runtime-engineer
- 2026-12-30 17:59 → 2026-12-30 18:06 runtime-engineer (T1242 and T1203 together)
- 2026-12-31 13:10 → (open) runtime-engineer

## Result

Staged in the worktree, not committed: no test has run with the change. Self-check: `selfcheck/T1203-code.tsv`.

- Code: `headers (p, id)`, `parameters_of_others` and `check.calls.parameter` (semantics); `header_definition`, `returned_by_header` (ir); `returns_elsewhere`, `result`, `unknown_parameters`, FORMAT 27 (graph, analyze.rs).
- Tests: `contained_cases.txt` (96 programs, three ways), three in `lint.rs`, two in `graph.rs`, the program RHOUT turned round in `micro_focus.rs`.
- Expected values: from the rows; the separate form gives them on main in run, compiled and Java (52 programs), cobc 3.2 those of CALLS-1510.
- New rows CALLS-1548 to 1550 for B1 and B3 (ids to be entered in `row-ids.md`); a caller of `headers` which the design did not have, `calls::within`, is on the page.
- Java, CALLS-1537: marked `wrong` until T1215 is merged; then the test says to write `yes`, and the row becomes `ok`.

Command for tomorrow (then commit, then `tools/dev/precheck.sh 041bf5e0a` once):

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1203-returning 'cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --exact contained_cases; cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test files_and_calls --test nested_and_shared --test recursion; cargo test --locked --no-fail-fast -p cobaltite-semantics; cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_prototypes --test micro_focus_conventions; cargo test --locked --no-fail-fast -p cobaltite-cli --lib -- analyze::; cargo test --locked --no-fail-fast -p cobaltite-cli --test lint --test graph --test graph_cases --test graph_warnings --test analyze_output --test analyze_sources --test semantics --test check_for --test library_routines --test json'
```

## Notes for others

- Finding: the graph has no `PASSES` for `RETURNING` or `GIVING` of a `CALL` with RM/COBOL, GnuCOBOL and IBM, also where the item is one of the program called, and tells nothing of it.
- The web search for B5 was in English only; evidence.md asks for Japanese and Chinese too.
