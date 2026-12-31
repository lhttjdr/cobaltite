---
id: T1320
title: Micro Focus: a constant-name refused in LINAGE, report numbers, BY VALUE SIZE and section numbers
short: MF：LINAGE、报表等处写常量名被误拒
state: blocked
wait_reason: "等 T1317 的代码"
priority: high
size: S
estimate_h: 2.7
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1321
branch: t1321
depends: [T1317]
claims: []
progress: 0
batch: -
---

## Brief

Study T1317 (studies/T1317.md): HRLHLHCLANU014F005 allows a constant wherever an integer is required; LINAGE, report numbers (PAGE LIMIT, LINE, COLUMN), BY VALUE SIZE and section numbers refuse one, each in its own place. BLOCK, OCCURS and ADVANCING are right. One reader of an integer or constant for all.

## Log

- 2027-01-01 02:01 pm: design waits for T1317, which is coded after delivery 308; no new COBOL task before the new board (T1297) shows the live tasks

- 2026-12-31 22:17 task-investigator: studies/T1320.md submitted: LINAGE, all report numbers, SIZE, VALUE FROM, section number, level number, SYMBOLIC CHARACTERS. Compiled programs not run.
- 2026-12-31 23:52 feasibility-checker: S1 passed, coded after T1317; LINAGE-COUNTER has the digits of the literal as written (HRLHLHCLANU020); SECTION K needs no grammar in Micro Focus, but the graph shows a paragraph K today. studies/T1320.md, 9.

## Time

- 2026-12-31 21:17 → 22:17 task-investigator, loop 0 study (counted in T1321)
- 2026-12-31 22:26 → 2026-12-31 23:52 feasibility-checker (T1321 and T1320 together, about an hour of it waiting for the pool)

## Result

## Notes for others
- 2026-12-31 22:17 pm: after the code of T1317; D2 (a); S3 is T1376.
- 2026-12-31 23:53 pm: the graph's paragraph K for SECTION K. is corrected with S2.
