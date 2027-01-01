---
id: T1265
title: "Micro Focus: which programs are loaded: AA.cbl holding BB beside BB.cbl holding AA calls the wrong program; a copy of a file with the same PROGRAM-ID ends the run"
short: "Micro Focus：多文件时调用到错误的程序"
state: ready-to-merge
batch: 310
priority: high
size: M
estimate_h: 6
depends: [T1223]
worktree: /home/demo/Workspaces/koopa-rs-t1265-code
branch: t1265-code
claims: []
progress: 100
updated: 2027-01-01 02:12
parent: T1223
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

CALLS-1572, 1573; slice 2c of T1223; by HRLHLHPDF804/805 an unloaded program is found by its file name.

## Log

- 2027-01-01 02:40 pm: slice 1 passed all loops (26229d8782) and closes this task; slice 2 (programs loaded by file name) is T1373, which waits for the user
- 2026-12-31 22:16 task-investigator: study written: studies/T1265.md; 22 layouts tried with main bea9978514 by run and check, 15 by Java, 5 by graph; compiled not tried (native library of 12-30)
- 2026-12-31 22:53 internal-designer: design of slice 1: design/mf-file-names-of-programs.md "Several programs of one name", CALLS-1573, 1940 to 1969, GRF-157; 61 layouts tried, rule run as a model and by hand-written Java. The "any other copy" rule of the study check is narrowed to a statement by the PROGRAM-ID: else A.cbl and B.cbl with one PROGRAM-ID, called by their files, would stop, which run today
- 2026-12-31 22:57 internal-designer: committed 070d2d5346, docs tests green, design submitted
- 2026-12-31 23:14 internal-designer: the return of 23:02 answered, commit d73a781707, submitted again
- 2026-12-31 23:22 internal-designer: the return of 23:15 answered, commit ebf7d2c07e, submitted again
- 2027-01-01 01:50 runtime-engineer: slice 1 coded, commit 2ecf9b14a8 of t1265-code on t1150-2 140e69e852 (moved there with git rebase, as t1150-2 was rewritten; the 3 design commits have new ids, so t1265-2 needs the same move). Tests and precheck green: selfcheck/T1265-logs. Precheck ran on 35e4a1b93b; after it only the cases of CALLS-1782 of the base changed, whose tests were run again.
- 2027-01-01 01:50 runtime-engineer: found: CANCEL by a literal with the name of a file, of a program which has not come back: cancelled_by of Java asks findings with By::Cancel, which has no files, so checkNotRunning may be missing there; seen by reading, not run, older than this task.
- 2027-01-01 02:06 runtime-engineer: P19 answered: commit 9ab38bea76 of t1265-code (on t1150-2 5de958b9e7; the code of slice 1 is now 352d9940c1), CALLS-1976 to 1978, design, guide in en, zh, ja; no product code changed. Design submitted; the code can only be submitted after its pass. Slice 2 not begun.
- 2027-01-01 02:12 runtime-engineer: P20 answered: commit bf9bb19f65 of t1265-code, no rebase: the rule in design and guide, row CALLS-1979 (UCA018); precheck against 9ab38bea76 ok. Design submitted; the code after its pass.

## Time
- 2026-12-31 21:17 → 2026-12-31 22:16 task-investigator (T1265 and T1278 together, 35 min of it waiting for the build)
- 2026-12-31 22:16 pm: D1 (c) stop with a new point naming both programs, as the pages give both answers; D2 (b), D3 (a), D4 (a). Slices 1 (3 h, first) and 2 (2 h) here, after T1286; slice 3 is T1373. The web search comes before the point is registered.
- 2026-12-31 22:26 → 2026-12-31 22:53 internal-designer (T1265 and T1278 together)
- 2026-12-31 22:58 pm: the narrowed rule is right (a stop only for a CALL by the PROGRAM-ID); CALLS-1598 and one ENTRY in two copies go to T1373.
- 2026-12-31 23:04 → 2026-12-31 23:14 internal-designer (T1265 and T1278 together)
- 2026-12-31 23:16 → 2026-12-31 23:22 internal-designer (T1265 and T1278 together)
- 2026-12-31 23:24 → 2027-01-01 01:50 runtime-engineer, slice 1 code (131 min without the stop by the limit, about 60 of them in the queue of the pool)
- 2026-12-31 23:54 pm: search done (evid-0101, #mf-call-name-two-files): for loaded programs the pages give the full rule (already loaded first, then the file), for linked ones only prcall 2.1.1.1. D1 stays (c) until the user says which way is the default; T1373 brings the setting loaded or linked.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
- 2027-01-01 01:58 → 2027-01-01 02:06 runtime-engineer, P19
- 2027-01-01 02:07 → 2027-01-01 02:12 runtime-engineer, P20
