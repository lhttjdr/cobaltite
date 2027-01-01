---
id: T1402
title: "Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF"
short: "Micro Focus 9.0：不加 --rules MF 就什么都运行不了"
state: merge-queue
updated: 2027-01-01 11:04
priority: high
size: S
estimate_h: 3
worktree: koopa-rs-t1402
owner: runtime-engineer
depends: []
after: []
claims: []
kind: code
batch: 311
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- studies/T1401.md, row 1 of list 1, assumptions A1 to A3: `releases/MF.toml` has no `checked` entry for 9.0 although the six storage pages say the same as in 11.0. Every program is refused at `MF:VC-9.0`.
- Read the pages of each release for the storage rules, then the entry; README, compatibility and version pages, option pages in en, zh, ja; tests at 9.0 in run, compiled, Java, layout and graph.
- First of the work on 9.0: everything else rests on it.

## Log
- 2027-01-01 07:53 feasibility-checker: study checked and passed (studies/T1401.md, Checked for T1402; points): storage pages of 9.0 and 8.0 proved, 10.0 rests on 9.0, 12.0 and the change notes (its Japanese pages are those of 8.0); with the entry run (31,830 programs) gives no other result, compiled and Java differ from run as at 12.0 (2,044); four tests hold the refusal. Two bare refusals found (level 78 with ** or B-AND at 9.0/10.0; SET ... AS a TYPE at 9.0).
- 2027-01-01 08:36 internal-designer: design e3c491818d and ba80e9fd2f in t1402: design/rules-as-data.md "Storage rules by release", rows RAD-076 to 088, DAT-979 to 981, GRF-174, 175; what to change file by file in three languages: selfcheck/T1402-guide.md. The entry of 10.0 rests on 10.0's own English pages (23 fetched, in reference/ and S3), not on 9.0 and 12.0 as the study had it. A trial with the entries: 359 programs of the tests at these releases are compared in three_ways from now on, one needs a line in differences.tsv, which the study did not see. Docs tests green.
- 2027-01-01 09:22 runtime-engineer: code 0e0776ebf8 in t1402: entries, help, tests, rows, pages; DAT-979 to 981 of the design are DAT-982 to 984; rules crate, rules.rs, graph.rs, guide_strict, help, data_cases, backend, language server green. Precheck, whole three_ways and controls follow.
- 2027-01-01 09:40 runtime-engineer: precheck of 0e0776ebf8 against 6445da55d: ok, all steps (selfcheck/T1402-logs/precheck.log); condition 1 of the design review (note 6, 8.0 to 10.0, en/zh/ja) is in 0e0776ebf8. The full run of three_ways began on i-0b67e7eb23d279fbb and stopped with the session after ids_of_coverage_are_those_of_the_graph and ids_of_the_graphs_of_the_case_tables passed (scratch T1402-code/long.log).
- 2027-01-01 09:59 runtime-engineer: continue T1402: whole three_ways with COBALTITE_GOLDEN=full and the controls (one build, MUT switches; differences.tsv line) queued on the pool with any.
- 2027-01-01 10:06 runtime-engineer: the run of the session before is still alive on the pool (pid 3716405, output scratch T1402-code/long.log): three_ways full since 09:44 on i-0b67e7eb23d279fbb, then its controls; my duplicate queued run stopped. Code submitted: gate.py submit T1402 code; precheck green at 0e0776ebf8; long three_ways and controls still going (told in the submit line).
- 2027-01-01 10:09 rules-reviewer: code 0e0776ebf8 returned: no code fault found (entries, help, patch warning, refusals 3.0-7.0/LEVEL-19..21, check warning under storage_checked, graph ids and --base sentence, docs and note 6 en/zh/ja, tests at 8.0/9.0/10.0 in run/compiled/java/layout/graph/check all read true), but controls.log and three-ways.log named in selfcheck/T1402-code.tsv do not exist at submit and tests.log holds only 3 suites, so the design-review condition (whole three_ways with ids_of_coverage_are_those_of_the_graph and coverage_of_java_is_that_of_run) and the controls are not evidenced; rerun to the end, store the logs, correct the lines (control, question, valid, claim), submit again.
- 2027-01-01 10:48 runtime-engineer: run 0e0776ebf8 on i-0b67e7eb23d279fbb ended; raw log selfcheck/T1402-logs/three-ways-and-controls.log (576 KB). Full three_ways (COBALTITE_GOLDEN=full): 34 passed, 1 failed (three_ways), 1 ignored; 68265 programs (56638 tests + 11627 generated), 3198 s. Passed: results_of_run (65014 programs, 3366 changed, 137 s), ids_of_coverage_are_those_of_the_graph (31827 of 58792), ids_of_the_graphs_of_the_case_tables (13249), coverage_of_java_is_that_of_run. three_ways: 48 wrong, each dialect MF (none at 8.0/9.0/10.0/LEVEL-22/LEVEL-23): the 18 lines of 07ad625399 (status since T1279) and the UNSTRING 255 of aa3c12f3c7 (ef1febf3bd), both in batch311, not in the branch base 6445da55d. Controls in the same log: without the differences line three_ways red for compiled_as_native_code#d11dbe0c MF:VC-9.0 (java out); without the three entries (one build) red: rules options dump, releases, project, backend, lsp storage_rules, data_cases, graph (2), rules (2), guide_strict, help - every row RAD-076..088 and DAT-982..984, GRF-174, 175.
- 2027-01-01 10:49 runtime-engineer: joined tree batch311 12c03f7067 (has T1402 joined at 12127c8f56) in scratch worktree koopa-rs-t1402-join: three_ways selection of the 48 programs and DAT-982..984 on the pool (scratch T1402-code/join.log).
- 2027-01-01 10:50 runtime-engineer: joined-tree selection green: 598 programs (473 of the tests + 125 generated), 0 wrong, three_ways ok in 40.5 s; log selfcheck/T1402-logs/three-ways-joined-selection.log. Suites again for tests.log on i-080b1e9fad9866f98 (i-0b67 had 6.7 GB free; its finished folders of other tasks I do not remove).
- 2027-01-01 10:56 runtime-engineer: tests.log now the suites of the task at 0e0776ebf8, all green: rules lib 192, releases 9, data_cases 59, graph 136 (2 ignored), guide_strict 5, help 6, rules 9, backend 33, server 36, project lib 49 (534 passed, 0 failed). Code lines control, question, valid, claim corrected (logs: three-ways-and-controls.log, three-ways-joined-selection.log, tests.log); gate.py proof whole; code submitted again (returns of code: 1).
- 2027-01-01 10:59 rules-reviewer: code 0e0776ebf8 passed on the resubmission of 10:56 (logs stored, selfcheck lines corrected): tests.log 534 passed 0 failed 2 ignored; precheck of 0e0776ebf8 against 6445da55d ok 778 s; full three_ways 68265 programs 3198 s, 34 of 35 tests passed incl. results_of_run, ids_of_coverage_are_those_of_the_graph, ids_of_the_graphs_of_the_case_tables, coverage_of_java_is_that_of_run, three_ways failed 48 wrong all MF none at 8.0-10.0/LEVEL-22/23 (batch311 commits, green on joined 12c03f7067, 598 programs 0 wrong); controls red without the differences.tsv line (compiled_as_native_code#d11dbe0c MF:VC-9.0) and without the three entries (every RAD-076..088, DAT-982..984, GRF-174/175 row). Unit submitted in the author's name.
- 2027-01-01 11:03 unit test-reviewer: PASS. Read 0e0776ebf8 in t1402, design/rules-as-data.md and rows RAD-076..088, DAT-982..984, GRF-174/175; tests.log 10 binaries 534 passed 0 failed 2 ignored (ArcadeDB); precheck.log ok 778 s; three-ways-and-controls.log: full three_ways 68265 programs 3198 s, 34 of 35 passed, three_ways red 48 all MF (batch311 base, none at 8.0-10.0/LEVEL-22/23), joined selection 598 programs 0 wrong; controls red for the differences line and for the three entries (every row); 8.0/9.0/10.0 run, compiled, Java, layout, graph, check all in the suites; no speed check needed (changed paths rules/releases/MF.toml only, outside =speed; timings normal). Note for the coder: docs/zh/ai/graph-export/README.md says 基础层 where docs/zh/ai/graph-export/units.md says 底层.

## Where it stands
- Committed: 0e0776ebf8 on t1402 (entries, help, tests, rows, docs en/zh/ja). Clean tree. Joined into batch311 at 12127c8f56.
- Precheck: green (selfcheck/T1402-logs/precheck.log), commit 0e0776ebf8.
- Logs: tests.log (suites), three-ways-and-controls.log (full three_ways + controls, raw), three-ways-joined-selection.log (batch311 + T1402, 48 programs + DAT-982..984, 0 wrong).
- State: code submitted again at 10:56 (after the return of 10:09); unit loop waits for the code pass.
- Finding for the batch: on the branch base 6445da55d the full three_ways has 48 wrong at MF, fixed in batch311 (07ad625399, aa3c12f3c7).
- Blocked: none.

## Time
- 2027-01-01 07:53 → 2027-01-01 08:36 internal-designer (43 min)
- 2027-01-01 08:41 → 09:40 runtime-engineer (59 min)
- 2027-01-01 09:59 → 10:56 runtime-engineer (57 min)

## Result
Code 0e0776ebf8 in t1402 (joined into batch311 at 12127c8f56): `checked` for storage at VC-8.0, VC-9.0 and VC-10.0 of `crates/cobaltite-rules/releases/MF.toml` (pages of each release; 10.0 the English ones), the help of `--dialect`, levels 23 and 24 of the desktop, tests and rows RAD-076 to 088, DAT-982 to 984, GRF-174 and 175, one line of `differences.tsv`, docs en/zh/ja (README, compatibility 4 places and note 6, dialect-versions with the second table, using/strict, ai/graph-export, compatibility-notes).
Tests: precheck of 0e0776ebf8 against 6445da55d ok, 778 s, all steps (`selfcheck/T1402-logs/precheck.log`). Suites at 0e0776ebf8: 534 passed, 0 failed, 2 ignored (`tests.log`: rules lib 192, releases 9, data_cases 59, graph 136, guide_strict 5, help 6, rules 9, backend 33, server 36, project 49). Controls (`three-ways-and-controls.log`): without the differences line three_ways red for `compiled_as_native_code#d11dbe0c MF:VC-9.0` (java out); without the three entries of 8.0, 9.0 and 10.0 (one build) red: releases, project, rules, guide_strict, help, options dump, backend, language server, data_cases, graph (RAD-076 to 088, DAT-982 to 984, GRF-174, 175).
Whole three_ways at 0e0776ebf8 (COBALTITE_GOLDEN=full, 68265 programs, 3198 s): 34 of 35 tests passed, including results_of_run (65014 programs, 3366 changed), ids_of_coverage_are_those_of_the_graph, ids_of_the_graphs_of_the_case_tables and coverage_of_java_is_that_of_run. `three_ways` failed with 48 wrong, every one dialect MF, none at 8.0/9.0/10.0/LEVEL-22/LEVEL-23: 18 of 07ad625399 (status of the differences since T1279) and 13 of aa3c12f3c7 (= ef1febf3bd, UNSTRING 255). Both commits are in batch311 and not in the base 6445da55d; on batch311 12c03f7067 with T1402 joined (12127c8f56) the 48 programs and DAT-982 to 984 are green (598 programs, 0 wrong, `three-ways-joined-selection.log`).
Affected: none, as the commit says (no program stops or has another result; at 8.0/9.0/10.0/LEVEL-22/LEVEL-23 programs run without --rules, check loses the warning, graph ids of methods with a group parameter change). No Changed-results line: these programs were left out, not in results.tsv.
Open: code loop submitted again 10:56 after the return of 10:09; unit loop next. Nothing blocked. For the batch: batch311 already joins T1402 at 12127c8f56; the 48 wrong of the full three_ways on the bare base 6445da55d are batch310's, fixed in batch311.

## Notes for others
- i-0b67e7eb23d279fbb had 6.7 GB free at 10:51 (t-t1340b 14G, t-t1340v 9.5G, t-t1390 7.7G); pool-run there refused, the suites ran on i-080b1e9fad9866f98.

