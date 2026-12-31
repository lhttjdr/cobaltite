---
id: T1156
title: One answer for shared storage: slices 3 to 8 of design/shared-storage.md
short: 根源：重叠判断统一（其余步骤）
state: merge-queue
batch: 309
priority: high
size: S
estimate_h: 5
actual_min: 228
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1156
branch: t1156
sprint: 306
depends: [T1127, T1126]
claims: []
progress: 100
started: 2026-12-31 05:57
updated: 2026-12-31 23:44
kind: code
phases: [study, design, code, unit]
---

## Brief

Design passes with T1127. Slice 3 Java READ INTO of a GLOBAL record (SHS-021, 022); slice 4 check and graph with SAME AREA (SHS-026, 033; DFL-279 is changed there: it contradicts the run and HRLHLHPDF20A); slice 6 after T1126 (held.rs). SHS-036 stays unsettled (IBM p. 184).

## Log
- 2026-12-31 06:12 task-investigator: loop 0 study: studies/T1156.md. Scope is slices 2a–2c (from T1127 notes) and 3–8 (title + design §12; 5, 7, 8 not in the brief, D1). Trials with the 12-30 12:41 binary (run, compiled, Java, check, lint, analyze) in `/tmp/claude-1000/s/880630107846/scratchpad/T1156`. Size S / 6 h is too small: ~20–24 h, size L, cut into 7 tasks (D2). Assumptions A1–A13 for feasibility-checker; decisions D1–D6. Progress 15%: study written, gates not yet passed.
- 2026-12-31 06:23 feasibility-checker: study passed with corrections in studies/T1156.md §9 "Checked" and selfcheck/T1156-points.md P1-P15. A1, A2, A5-A9, A11 proved; A3 proved with the note that no engine calls shares_late on Point/PointBy/SetObject today; A4 rule proved but count 6816 fixed-shape cases (not 5470), LEAD-SECOND 9/98 the limit; A10 refuted as complete list (more range comparisons); A12 open and 5 h too low (sharing.rs 918 + nest.rs 649 + executed.rs 207 + 11 helpers); A13 scope wider (graph, sqlca, calls). gz2 with cobc 3.2: [1234    ]; cic with --input format=1 [cics] prints "ran". Cut: 7 tasks sum 25 h, chain 4→6→7 and 4→8, 2a/2b separate reviews per design §12; D6 already T1204; SHS 151+ free; T0048/T1242/T1203/T0948/T1070/T1196/T1211 claims on later-slice files named. Progress 20%: loop 0 passed, PM decides D1-D6 and D2.

- 2026-12-31 18:57 internal-designer: loop 1 design of slice 2b (SET, MF and IBM), commit 59dc784197 on t1156; gate submitted. Rows SHS-191 to 214 (ids reserved to 220). Hours for the slices, code and unit test, by estimate: 2b 3.5-4, 3 1.5, 2c1 2, 2c2 3, 5a 1.5, 6a 2, 4a 3, 4b 2.5, 5b 1, 6b 3, 7a 4, 7b 3.5, 8 2.5. T1139 can rely on given.rs, first_there, share_storage, of_storage and the graph as they are until 4a (SAME AREA in first_there). T1150 (CASE) shares nothing with this task. Found: SET of numbers takes the sender again for each receiver (probe stt: 2, by IBM p. 470 and HRLHLHPDFC03 3; MF, IBM, three ways, without a message): no task has it. T1220 closes with 2b. The gate line says 28 probes; there are 27.

- 2026-12-31 19:22 internal-designer: round 2 of the design of slice 2b, with T1322 in it; six points of the return fixed, gate resubmitted. When a receiver is found is settled for each format by a page (docs/evidence/README.md#subscripts-of-set), so no new unspecified point is needed; for the address of a LINKAGE record under IBM (SHS-208, 209) that page is the ISO draft, as IBM is silent. 2b now 5 to 5.5 h code and unit. WHN-167 changes to 33 for MF, IBM, ISO with the code. SHS ids reserved to 225.

- 2026-12-31 19:37 internal-designer: round 3, slice 2b1 alone, commit f16f249b2a; gate resubmitted. 2b2 (IBM, address of a record; SHS-223 to 225) is in five lines in section 13 and waits for the pass of 2b1. SHS ids to 225 are all used; 2b2 needs new ones and a point code. 2b1 about 4.5 h code and unit.

- 2026-12-31 19:41 internal-designer: round 4, slice 2b1, commit cc65bc9184; gate resubmitted. The model had not shown the fault: it held a subscript only where an earlier receiver surely changes it, and left out those in LINKAGE by a fixed exception; the code holds on "may" (held.rs can_share). For the engineer, from the return of round 3: `hold` must not run for a receiver of IBM for which `is_moved` is true (section 8; SHS-226), and RM refuses sqa.cbl, so SHS-220 has it for ISO alone. The return in gates.tsv has these two points and no further list.

- 2026-12-31 20:22 runtime-engineer: slice 2b1 coded, two commits on t1156 behind the merge of main: b052c550a8 (sender once, receivers by format, WHN-167) and the pairs (0cfa90d450, to be amended with `Changed-results:` and one clippy finding). 141 new cases in shared_storage_cases.txt (433 in all), 136 of them run green in the three ways before the last five; guides, design_cases, docs_contents, manual_pages green on both. Precheck of the whole runs. Files: selfcheck/T1156-code.tsv, selfcheck/T1156-logs/code-*.log. The worktree /home/demo/Workspaces/t1156-base (main, for claims about before) is mine and goes at the end.

- 2026-12-31 20:49 runtime-engineer: slice 2b1 handed over: e3be846688 and a7e7e49099 on t1156. Precheck of the whole on 0cfa90d450 (188 tests green; clippy and results to correct), on a7e7e49099 without tests: ok; suites.log 22 binaries. results_of_run: 3 programs changed, all WHN-167.

- 2026-12-31 22:53 runtime-engineer: round 2 of 2b1 on delivery 307: 2a4ef32473, 37bc2e1e7d. Hitachi by the standard (HIT-363, guide); Changed-results names 155 programs; 13 controls built and red (code-controls.log); 4 programs with CICS and SQL in compile/. Old tip kept as branch t1156-round1.

- 2027-01-01 01:13 runtime-engineer: fault of 309 (case 392) corrected on t1156-java, b0a58fab0a, from 88bceb1b8a: rows SHS-228, 229; Java alone.
- 2027-01-01 01:14 rules-reviewer: b0a58fab0a (t1156-java, delivery 309) PASS, by reading: each hidden number of SET is looked at before its variable, later receivers at their turn; what has P or more than 18 digits without a type is still refused. held.rs:192 is_held_item counts for MOVE, ADD, STRING too (order of looks alone): their Java suites belong to the test.

- 2027-01-01 01:52 runtime-engineer: join correction for 309 on t1156-chk, 2381e62fe0 from 131bec4a39: CHK-139, 140, 143a, 143b, 145 by the page (IBM, SET of pointers). No code.

## Time
- 2027-01-01 01:42 → 01:52 runtime-engineer (CHK cases of 309, 10 min)
- 2027-01-01 00:58 → 01:13 runtime-engineer (Java, case 392; 15 min)
- 2026-12-31 21:03 → 22:53 runtime-engineer (code 2b1, return 1, 110 min, about half of it waiting for the pool)
- 2026-12-31 19:42 → 20:49 runtime-engineer (code 2b1, 67 min)
- 2026-12-31 19:39 → 19:41 internal-designer (return 3)
- 2026-12-31 19:26 → 19:37 internal-designer (return 2)
- 2026-12-31 19:03 → 19:22 internal-designer (return 1)
- 2026-12-31 18:17 → 18:57 internal-designer (40 min)
- 2026-12-31 05:57 → 06:13 task-investigator (16 min)
- 2026-12-31 06:13 → 06:23 feasibility-checker (10 min)

## Result

Slice 2b1 (code; 2a4ef32473, 37bc2e1e7d on t1156):
- SET takes the number it sends once, before the first receiver (all dialects but GnuCOBOL; closes T1322); later pointers of IBM and later object references have the subscripts of the first step.
- SET between operands which share storage stops with URR061 in run, compiled and Java, for Micro Focus and IBM; `check` tells it.
- 141 cases for SHS-019, 080 to 083, 090, 191 to 227; SHS-223 and 226 pinned as `wrong` with `today second`, 224 and 225 as they run.
- Affected: docs/using/overlapping-operands.md ("When SET shares storage"), move-subscripts.md ("SET"), other-results.md, en, zh, ja.
- Not here: slice 2b2 (IBM, record whose address the same SET changes) and the other slices.

## Notes for others

- 2026-12-30 10:48 pm: takes over the rules 2a (INSPECT of MF and IBM), 2b (SET), 2c (INSPECT of GnuCOBOL with LEADING) of design/shared-storage.md from T1127.
- 2026-12-30 pm: takes the GnuCOBOL rule of LEADING from studies/T1085.md (never missed in 5470 cases of fixed shape); SHS-096, 097 may lose their refusal.
- 2026-12-31 13:05 pm: wake.py: umbrella; slice 2a (T1287) passed and in next; remaining slices 2b/3: PM to create tasks.
- 2026-12-31 23:44 pm: unit passed; slice 2b2 is T1380; goes with delivery 309.
