---
id: T1230
title: "RETURN INTO of a short record: SORT fills each record before ordering, no length is left (73961600, status 0)"
short: "IBM：SORT 后 RETURN INTO 短记录用了未定义字节"
state: merged
priority: high
size: S
estimate_h: 0.5
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1226-justified
branch: t1226-justified
batch: 305
progress: 95
updated: 2026-12-31 13:05
---

## Brief

Defect row FILES-1113. IBM LR p. 444 calls the bytes undefined. run, compiled, Java.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1230.md, points, matrix. The premise of FILES-1113 does not hold: SORT fills records of one length with spaces (X3.23-1985 XI-17, HRLHLHPDFC04), IBM is silent. The real defect is RETURN from an SD with records of several lengths. Decisions D1, D2. Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked, web search made: IBM z/OS silent, IBM i pads with blanks. Design: design/files.md, "SORT and MERGE fill a shorter record with spaces"; record in docs/evidence/README.md; rows 1113, 1290 to 1295. No code: programs and expected values only. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: Last commit: the programs of the rows. Case 2 is T1263.
- 2026-12-30 19:48 runtime-engineer: not begun: T1226 stopped at its design (see there). Nothing found against this design; it does not depend on that point and can be coded alone.
- 2026-12-30 19:59 runtime-engineer: written: programs of FILES-1113, 1290 to 1295, section of read-into.md (en, zh, ja) with two remedies and "not yet", its test. No product code. All programs tried with main of 12:41 in run, compiled, Java, GC also with cobc 3.2: as the rows say (selfcheck/T1230-logs/). FILES-1293: the file has 2 to 3 bytes, as records longer than those of the SD are refused.
- For the pool (none up today), worktree koopa-rs-t1226-justified:
  - `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'COBALTITE_CASES=FILES-1113,FILES-1290,FILES-1291,FILES-1292,FILES-1293,FILES-1294,FILES-1295 cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- --nocapture file_cases every_row_has_its_program'`
  - `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- --nocapture every_row_has_its_program as_the_guide_tells'`
  - `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'COBALTITE_THREE_WAYS=FILES-1113,FILES-1290,FILES-1291a,FILES-1291b,FILES-1292a,FILES-1292b,FILES-1293,FILES-1294a,FILES-1294b,FILES-1295,file_cases.rs::return_into_of_a_short_record_as_the_guide_tells_hrlhlhpdfc04_hrlhlhpdfa01 cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- --nocapture'` (new programs in a table)
  - `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'tools/dev/precheck.sh 9d0e0e75b'`
- 2026-12-30 20:14 runtime-engineer: committed 82f399c39 and submitted. Check of cobaltite-cli without warnings, docs 11 of 11, precheck commit and text ok. Open: the pool run (progress 75: all but the unit test).
- 2026-12-30 20:54 runtime-engineer: after the return: 18a825ebf: remedies and values by dialect, a packed item stops where it is used, the key in all records, with their runs in the guide test. Submitted again. Time in the line of T1254.
- 2026-12-30 21:21 runtime-engineer: paused; the unit runs go on in the pool, logs and next step: tasks/T1254-*.md, last log entry.
- 2026-12-30 22:54 runtime-engineer: read logs 1 to 6: rows and guide green; every_row_has_its_program red only by the order of the programs (commit efc1e27e8 moves FILES-1270 to 1332 before FILES-1170); the other reds of 4, 5 and 6 are base reds of 302 (it/logs/B302-full1-reds.txt): into_moves 2, results.tsv 01 varies, debugging_lines cases, FILES-1160, when::tests and names::tests. Targeted tests and precheck in the pool now.
- 2026-12-30 23:09 runtime-engineer: unit test of efc1e27e8 in the pool (selfcheck/T1230-logs/unit.log): rows 1/1 ok, every_row 1/1 ok, guide tests 6/6 ok, three_ways of the 30 selected programs 1/1 ok (0 differ), semantics types 30/30 ok. Precheck against 9d0e0e75b: commit, text, check, clippy, rules ok; results and tests FAILED only by base reds of 302 (FILES-1160 and 6 cases of file_cases, when::tests, names::tests; `every_row_has_its_program` green in the full run). Unit submitted at the gate.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
- 2026-12-30 19:42 → 2026-12-30 19:48 runtime-engineer (6 min for both), code of T1226 and T1230 together
- 2026-12-30 19:49 → 2026-12-30 20:14 runtime-engineer (25 min), code of T1230
- 2026-12-30 22:47 → 2026-12-30 23:09 runtime-engineer (22 min), unit test of T1226 and T1230

## Binding (design review, round 1, 2026-12-30: pass)

- **The guide does not tell it, and neither does the registry.** No point is needed, as a standard which Enterprise COBOL supports settles it. But the user has to be able to read it: one paragraph in the guide (en, zh, ja) beside RETURN INTO in read-into.md: a shorter record of USING is filled with spaces if the records of the SD have one length; for IBM this is the rule of X3.23-1985, as its own pages are silent; a binary or packed item in it then has the bytes of spaces; what to do (records of one length in the file, or RECORD VARYING with DEPENDING ON). With the program of FILES-1113.
- The same paragraph says "not yet" of an SD with records of several lengths: the bytes behind a shorter record are used without a message (T1263). Today only design/files.md says it.

## Result

- Commit 82f399c39 (t1226-justified). No product code, so no program changes its result (Affected: none).
- Commits 18a825ebf and efc1e27e8: guide by dialect, programs before FILES-1170. Unit test: rows, guide tests, three_ways selected, semantics types green; precheck red only by base reds of 302 (see log).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
