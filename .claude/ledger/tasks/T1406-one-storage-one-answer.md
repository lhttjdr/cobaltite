---
id: T1406
title: "One storage, one answer: SAME AREA of Micro Focus and an EXTERNAL record described again are the same storage for every caller"
short: "SAME AREA 和重复描述的 EXTERNAL 记录：认不出是同一块存储，结果取决于先后顺序"
state: running
updated: 2027-01-01 10:16
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
depends: []
after: []
worktree: koopa-rs-t1338
claims: []
kind: code
batch: -
phases: [design, code, unit]
sprint: 2027-01-01
---

## Brief

- Slice 4a of T1338, cut out on 2027-01-01: design/shared-storage.md "One storage, one answer" and its section 10 on branch t1338 (7e6d75225d), rows MUF-658, SHS-033, SHS-241 to 247, DFL-279; review points P13, P14 in selfcheck/T1338-points.md. Its design passes with T1338's.
- Wrong on main today: INITIALIZE REPLACING and UNSTRING with an EXTERNAL record described again in a contained program (Micro Focus and IBM); functions beside a record of SAME AREA (Micro Focus).
- T1338 stands on it.

## Log

- 2027-01-01 09:33 runtime-engineer: 1baac7ae76 on t1338, submitted. The Java case of SHS-245 is SHS-247: its own program gives the same refused line of the class (selfcheck/T1406-logs/java-245-is-247.log). 15 controls, each red. Precheck ok.

- 2027-01-01 08:55 runtime-engineer: code and tests committed, 20b3e81ea8 on t1338, behind the join of batch310 (07ad625399) c7669ce691. Green: shared_storage_cases (the new rows), graph_cases 69/69, user_function_cases (3 tests of it), uses 55/55. P17: DAT001 and DAT003 do not change in 14 programs for each of four dialects; DAT010 is told less, as with SAME RECORD AREA (SHS-250, guide). Not done: precheck, controls.log, selfcheck, submit.

- 2027-01-01 11:15 runtime-engineer: cb8d256493 submitted for code. Precheck against 4b96e0153d ok (commit, text, check, clippy, rules, results, tests; 814 s). tests-for list 21 commands green after one guide test corrected for seven blocks (user_function_cases.rs); logs tests.log, precheck.log, sweep-*.log in selfcheck/T1406-logs.

- 2027-01-01 10:29 runtime-engineer: correction cb8d256493 on t1338 (the code return of 1baac7ae76): ItemEntry (area description and item) for every comparison of an area with an item number or name (P18 search fix, shared/held/when/looked_at/pointers/statements/java); P19 ISO 1985 changes for an EXTERNAL record or file described again (4000 twice, END, no point; GnuCOBOL unchanged), design/guide/rows; P20 MOVE T (K) TO N G1: 33 twice (main 33 then 35), design/guide/rows; rows SHS-251, 252 and 16 new cases; sweep 25 statements x 21 ways x 13 dialects against main on pool: 63 differences, all told (T1406: initialize/unstring/movesendergroup/sum/sum2 for EXTERNAL ways; batch310: MF exit 3->255 and RM string-subscripts message). Tests to run: tests-for list and precheck.

- 2027-01-01 12:08 runtime-engineer: second code return (11:43) addressed in the worktree: the TRUNC"ACU" refusal of statements.rs:1148 kept (the two descriptions of one EXTERNAL record are one record, as one description always was) and told: row SHS-253 and cases (two descriptions refused, one description refused, two MOVEs show 0501234), guide rows/example en/zh/ja (10 blocks), design item 3/4 and affected table, RM/COBOL row and paragraph (EXTERNAL record refused by fill character, file needs run.files.*, UNSTRING names run.string-subscripts), selfcheck line 4/40 corrected. Docs tests green locally; on pool the changed tests queued behind batch311 (t1379, t1273 ahead); then precheck and the MUT=1 control of statements.rs:1148.

- 2027-01-01 12:49 runtime-engineer: second correction committed f7e2a18c1d on t1338. Pool: the changed tests waited from 11:48 behind batch311 and its full test; at 12:48 all machines were ended (request ended: the last machine went away, nothing ran). Not done: shared_storage_cases subset + guide tests, full call_cases/user_function_cases, precheck against cb8d256493, MUT=1 control of statements.rs:1148 in koopa-rs-t1406ctl2 (script /tmp/t1406-runtime/t1406_control.sh), logs, gate proof/submit.

## Where it stands

- Commit f7e2a18c1d on t1338 (worktree clean): TRUNC"ACU" refusal told (SHS-253, cases and guide 10 blocks, design item 3/4/table), RM/COBOL told (design and guide rows/paragraph), selfcheck lines 4/40 and new reader/refusal/told/control/claim lines.
- Local: docs tests pass (design_cases, docs_contents, manual_pages). Main binary verified one-description refusal message in run/compile/java and remedy 0501234; branch structural check of the 10 guide blocks and SHS-253 sources passes.
- Blocked: no pool machine after 12:48 (batch311 full test ended all machines); next: subset test script /tmp/t1406-runtime/t1406r2_test.sh, precheck `tools/dev/precheck.sh cb8d256493`, control on /home/demo/Workspaces/koopa-rs-t1406ctl2, copy logs, gate proof/submit, update Result commit list.

## Time

- 2027-01-01 10:05 → 2027-01-01 11:15 runtime-engineer (code correction; T1406)
- 2027-01-01 08:16 → 2027-01-01 09:33 runtime-engineer (code; from 09:10 with T1338 beside it while tests waited)

## Result

20b3e81ea8, 1baac7ae76 and cb8d256493 on t1338, behind the join of batch310. `File::area` is the one place which joins files, for the run and the analysis; `ExternalId` makes two descriptions of an EXTERNAL record one area; `ItemEntry` (area description and item number) tells two descriptions apart in every comparison of an area with an item number or name, and `Place::is_same_item`/`is_same_start` ask it (P18: SEARCH T VARYING N2 runs in MF, IBM, ISO 1985, GnuCOBOL; SHS-251).

Affected: docs/using/other-results.md (en, zh, ja), "Two names of one storage" and its rows: INITIALIZE/UNSTRING with both names for MF, IBM and ISO 1985 (ISO 1985 shows 4000 twice and goes on to END; GnuCOBOL keeps 0040 and 0004), URR061 for a statement which reads the one and changes the other (MF, IBM), MOVE with a subscripted sender and a group receiver (33 twice; main gave 33 then 35 for MF, IBM, ISO 1985; SHS-252), a function beside the record of a file with SAME AREA (MF), check and lint. The graph: docs/ai/graph-export/README.md. Sweep 25 statements x 21 ways x 13 dialects against main: 63 differences, all told (design/shared-storage.md and selfcheck/T1406-code.tsv; the rest from batch310).

Left as it is: SHS-247, Java alone.

## Notes for others
