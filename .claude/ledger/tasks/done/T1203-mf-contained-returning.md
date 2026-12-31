---
id: T1203
title: "Micro Focus: a contained program with RETURNING is refused"
short: "Micro Focus：内含程序带 RETURNING 被拒绝"
batch: 307
state: merged
priority: high
size: S
estimate_h: 2.5
actual_min: 211
sprint: 306
from_sprint: 303
depends: []
claims: [crates/cobaltite-semantics/src/{calls,uses,prototypes}.rs, crates/cobaltite-graph/src/again.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-java/tests/micro_focus.rs, design/calls.md, design/cases/calls.tsv]
branch: t1203-returning
worktree: ../koopa-rs-t1203-returning
progress: 100
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

Valid code refused: crates/cobaltite-ir/src/calls.rs:572; HRLHLHDPF602, HRLHLHPDF403. Found by the study of T1145. run, compiled, Java; the graph, check and lint.

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).
- 2026-12-30 15:08 task-investigator: study written: studies/T1203.md, selfcheck/T1203-points.md, T1203-matrix.tsv (119 lines, 115 programs). One condition refuses it (ir/calls.rs:571); run and compiled are shown right by a stand-in (call convention 1024), Java by reading. New: USING or RETURNING of a GLOBAL LINKAGE item of the container panics in every dialect (semantics/calls.rs:1173, 1908). Estimate 2.5 h in two slices.
- 2026-12-30 16:13 feasibility-checker and internal-designer: study checked and passed; design written: design/calls.md 'Programs within another one', rows CALLS-1500 to 1509 (slice 1, crash) and 1520 to 1545 (slice 2, rule). The crash comes with every GLOBAL item of the container, also WORKING-STORAGE and FD. Java of slice 2 is by reading: first thing in its code.

- 2026-12-30 16:13 internal-designer: design handed in, f84d2c9df; docs tests green. No product code.

- 2026-12-30 16:56 internal-designer: review 1 answered, b3b1a467f: CALLS-150 to 159 restored (my script had dropped them by a prefix); crash for all dialects and header forms; GnuCOBOL as defect with the measurement; check and graph tell that the effect is not known.

- 2026-12-30 17:52 runtime-engineer: code written from b3b1a467f with B1 to B5, staged and not committed, as nothing ran; cargo check of cobaltite-semantics, cobaltite-java and cobaltite-cli without warning; docs, manual pages and design_cases green. Progress: code, tests, docs of all 51 rows; the unit test is left, Java of slice 2 first.

- 2026-12-31 13:20 runtime-engineer: merged origin/main (7422a14af, batch 305) into t1203-returning; conflicts resolved (main already has most of the patch via join/T1187, kept main's newer code, our diffs left in graph/calls.rs args loop, ir, uses, ids, tests, docs); c1925dea6.
- 2026-12-30 18:06 runtime-engineer: review 1 answered: words of `parameter`, RETURNING of an item below level 01 (CALLS-1551), the graph of one program. Patch against the state merged into b303try: ~/.cobaltite/scratch-moved/T1203/code/round1.patch. cargo check without warning, docs tests green, no test run.
- 2026-12-31 15:37 runtime-engineer: code returned for CALLS-1517 (written by analogy with USING, never run); 1d7be68ce: two programs in contained_cases, run and compiled as expected, Java not yet (partial numeric item); contained_cases and design_cases green; resubmitted code.
- 2026-12-31 15:33 runtime-engineer: unit returned (rows against tests); a6aacdd44: CALLS-1509 java no, 1513 words compared, 1545/1510/1516/1549/1526 narrowed, 1517 new (no-test), graph lines for 1500/1502/1503/1505/1506/1514/1516, lint ISO 2014/2023, calls-1530-outside shows A; lint, graph, contained_cases, design_cases green (selfcheck/T1203-logs/unit-fix.log); resubmitted unit.
- 2026-12-31 15:27 runtime-engineer: unit loop on 87e451c37 green: contained_cases ok; call_cases 14, graph 131 (2 ignored), lint 20, three_ways 30 (1 ignored); java micro_focus 166; interp conventions 31, prototypes 44; semantics (lib 46 and its test files) ok; rules design_cases 5, docs_contents 3, manual_pages 3; cli lib 8; precheck 87e451c37 against 118f80ca7 ok (911 s). Logs selfcheck/T1203-logs/{tests,suites,unit,precheck}.log. Submitted unit.
- 2026-12-31 14:56 runtime-engineer: session ended 14:51 during the unit loop; contained_cases had finished green on 87e451c37 (scratch-moved/T1203/unit-tests.log), the suites run was cut off; suites, cli lib and precheck started again.
- 2026-12-31 14:35 runtime-engineer: code passed (87e451c37); unit loop started in the pool on 87e451c37: contained_cases, call_cases/graph/lint/three_ways, java micro_focus, interp prototypes/conventions, semantics, cli lib, rules, docs, full precheck 118f80ca7; logs copied to selfcheck/T1203-logs/ as tests/suites/unit/precheck.log (code loop logs kept as code-*.log).
- 2026-12-31 14:35 runtime-engineer: resubmission returned on two control lines of selfcheck/T1203-code.tsv; corrected as the reviewer stated (no repo change); resubmitted code.
- 2026-12-31 14:25 runtime-engineer: fixed design_cases (path without line), amended 87e451c37; local docs tests green (design_cases 5, docs_contents 3, manual_pages 3; selfcheck/T1203-logs/docs-round3.log); resubmitted code.
- 2026-12-31 14:10 runtime-engineer: code review round 3 returned; fixed design/calls.md (CALLS-1551 in Cases, format conclusion, 1024 test, Java check_returned_is_there), guide sentence and dialects (en/zh/ja), row CALLS-1551 wording, selfcheck lines and IR control lines, task Affected section; no code change.
- 2026-12-31 13:58 runtime-engineer: precheck ok (1489 s): commit/text/check/clippy/rules/results/tests; tests: call_cases graph lint three_ways 195 passed, java micro_focus 166, semantics lib 46, graph lib 44, ir lib 24, rules 46. Self-check: selfcheck/T1203-code.tsv; logs selfcheck/T1203-logs/. Submitted code at gate.
- 2026-12-31 13:32 runtime-engineer: squashed branch onto 118f80ca7 (merge of origin/main at 7422a14af/118f80ca7 into t1203): one commit 794f0fb42. Tests in pool: contained_cases 96 programs ok, cobaltite-java (micro_focus, files_and_calls, nested_and_shared, recursion) ok, cobaltite-semantics ok, interp prototypes/conventions ok, cli lib analyze ok, lint/graph/graph_cases/graph_warnings/analyze_output/analyze_sources/semantics/check_for/library_routines/json ok; lint parameters_which_are_items_of_another_program fixed for main's check --json --for run and green in run 2. Precheck on 794f0fb42 against 118f80ca7: commit/text/check/clippy/rules/results ok; tests step (full three_ways, triggered by selection.rs) running.

## Where it stands
- Committed 794f0fb42 and 87e451c37 on t1203-returning (base 118f80ca7); working tree clean.
- Code resubmitted on 1d7be68ce (87e451c37 passed; then unit return and CALLS-1517: tests and rows only); unit to be submitted after its pass.

## Time
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
- 2026-12-30 15:09 → 2026-12-30 16:13 feasibility-checker, internal-designer (T1242 and T1203 together; paused about 40 minutes)
- 2026-12-30 16:27 → 2026-12-30 16:56 internal-designer (T1242 and T1203 together)
- 2026-12-30 17:30 → 2026-12-30 17:52 runtime-engineer
- 2026-12-30 17:59 → 2026-12-30 18:06 runtime-engineer (T1242 and T1203 together)
- 2026-12-31 13:10 → 2026-12-31 13:58 runtime-engineer
- 2026-12-31 14:35 → 2026-12-31 14:51 runtime-engineer (unit loop)
- 2026-12-31 14:55 → 2026-12-31 15:27 runtime-engineer (unit loop)

## Result

Committed 794f0fb42 and 87e451c37 (review round 3: design, guide, row 1551 wording, docs tests green) on t1203-returning, on 118f80ca7 (batch 305 + ledger; origin/main 7422a14af merged in the work). Self-check: `selfcheck/T1203-code.tsv`; logs `selfcheck/T1203-logs/{tests,suites,unit,precheck}.log`.

- Code: `header_definition` and `returned_by_header` (crates/cobaltite-ir/src/calls.rs): an item of the container in USING, RETURNING, GIVING or CHAINING of a contained program is refused before the run with what to do; RETURNING in the header is refused for IBM (pp. 263-264, "Nested programs") and runs for Micro Focus. `parameters_of_others` and `check.calls.parameter` (crates/cobaltite-semantics/src/{uses,ids}.rs): check and lint tell once that what is done with the argument is not known. `unknown_parameters` for an item argument whose parameter is null (crates/cobaltite-graph/src/calls.rs). The crash fix, `returns_elsewhere`, `gives`, `unknown_parameters` in the graph and analyze, and the value `parameter` were already on main (T1187/join) and are kept.
- Tests: `contained_cases.txt` (96 programs, run/compiled/Java, CALLS-1520 to 1547), three in `lint.rs`, two in `graph.rs` (CALLS-1501 to 1516, 1545, 1548 to 1551), RHOUT turned round in `cobaltite-java/tests/micro_focus.rs`. CALLS-1537 is Java yes and ok (T1215 in main); CALLS-1551 names MF, IBM, GC, RM.
- Docs: design/calls.md, design/cases/calls.tsv (CALLS-1500 to 1551), docs/using/other-results.md, docs/using/json.md, docs/dialects/compatibility/README.md, docs/ai/graph-export/units.md, docs/evidence/micro-focus.md (web in English, Japanese and Chinese), en, zh, ja.
- Precheck on 794f0fb42 against 118f80ca7: ok (1489 s); commit ok, text ok, check ok, clippy ok, rules ok, results ok, tests ok; call_cases graph lint three_ways 195 passed 0 failed (3 ignored), java micro_focus 166, semantics lib 46, graph lib 44, ir lib 24, rules 46. No Changed-results.
- Affected: none that ran before stop or change; see ## Affected. Guide docs/using/other-results.md (en, zh, ja).
- Notes: B5 done (ja/zh search recorded); the old note about no PASSES for RETURNING/GIVING of RM, GC, IBM is resolved on main by T1187.

## Affected

- Programs which ran before and now stop or give another result: none. Programs with an item of a program around in the header of a contained program (USING, RETURNING, GIVING, CHAINING) crashed before and are refused before the run with the message and remedy in docs/using/other-results.md; Micro Focus programs with RETURNING in the header of a contained program were refused and now run as a separate one. Guide: docs/using/other-results.md, section "A parameter which is an item of the program around it" (zh/ja too), tested in four dialects.

## Notes for others

- none open. Row ids CALLS-1500 to 1547 entered in `row-ids.md` (1548 to 1551 were there).
- 2026-12-31 15:38 pm: unit PASSED on 1d7be68ce; next delivery after 306.
