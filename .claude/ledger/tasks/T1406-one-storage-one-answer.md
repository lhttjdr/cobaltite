---
id: T1406
title: "One storage, one answer: SAME AREA of Micro Focus and an EXTERNAL record described again are the same storage for every caller"
short: "SAME AREA 和重复描述的 EXTERNAL 记录：认不出是同一块存储，结果取决于先后顺序"
state: running
updated: 2027-01-01 08:06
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

- 2027-01-01 08:55 runtime-engineer: code and tests committed, 20b3e81ea8 on t1338, behind the join of batch310 (07ad625399) c7669ce691. Green: shared_storage_cases (the new rows), graph_cases 69/69, user_function_cases (3 tests of it), uses 55/55. P17: DAT001 and DAT003 do not change in 14 programs for each of four dialects; DAT010 is told less, as with SAME RECORD AREA (SHS-250, guide). Not done: precheck, controls.log, selfcheck, submit.

## Time

- 2027-01-01 08:16 → (open) runtime-engineer (code)

## Result

## Notes for others
