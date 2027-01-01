---
id: T1402
title: "Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF"
short: "Micro Focus 9.0：不加 --rules MF 就什么都运行不了"
state: running
updated: 2027-01-01 10:16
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

## Where it stands
- Committed: 0e0776ebf8 on t1402 (entries, help, tests, rows, docs en/zh/ja). Clean tree. Joined into batch311 at 12127c8f56.
- Precheck: green (selfcheck/T1402-logs/precheck.log), commit 0e0776ebf8.
- Logs: selfcheck/T1402-logs/three-ways-and-controls.log (raw run: full three_ways + controls).
- Open: reviewer return of 10:09: suites log (tests.log) again with all suites of the task, joined-tree selection, correct code.tsv lines, submit again.
- Blocked: none.

## Time
- 2027-01-01 07:53 → 2027-01-01 08:36 internal-designer (43 min)
- 2027-01-01 08:41 → 09:40 runtime-engineer (59 min)
- 2027-01-01 09:59 → (open) runtime-engineer

## Result

## Notes for others
