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
---

## Brief

- Slice 4a of T1338, cut out on 2027-01-01: design/shared-storage.md "One storage, one answer" and its section 10 on branch t1338 (7e6d75225d), rows MUF-658, SHS-033, SHS-241 to 247, DFL-279; review points P13, P14 in selfcheck/T1338-points.md. Its design passes with T1338's.
- Wrong on main today: INITIALIZE REPLACING and UNSTRING with an EXTERNAL record described again in a contained program (Micro Focus and IBM); functions beside a record of SAME AREA (Micro Focus).
- T1338 stands on it.

## Log

## Time

## Result

## Notes for others
