---
id: T1230
title: "RETURN INTO of a short record: SORT fills each record before ordering, no length is left (73961600, status 0)"
short: "IBM：SORT 后 RETURN INTO 短记录用了未定义字节"
state: running
priority: high
size: S
estimate_h: 0.5
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1254-from
branch: t1254-from
batch: 304
progress: 35
updated: 2026-12-30 19:26
---

## Brief

Defect row FILES-1113. IBM LR p. 444 calls the bytes undefined. run, compiled, Java.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1230.md, points, matrix. The premise of FILES-1113 does not hold: SORT fills records of one length with spaces (X3.23-1985 XI-17, HRLHLHPDFC04), IBM is silent. The real defect is RETURN from an SD with records of several lengths. Decisions D1, D2. Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked, web search made: IBM z/OS silent, IBM i pads with blanks. Design: design/files.md, "SORT and MERGE fill a shorter record with spaces"; record in docs/evidence/README.md; rows 1113, 1290 to 1295. No code: programs and expected values only. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: Last commit: the programs of the rows. Case 2 is T1263.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
