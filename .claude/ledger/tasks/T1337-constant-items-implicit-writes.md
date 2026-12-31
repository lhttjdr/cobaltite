---
id: T1337
title: CONSTANT items as targets of implicit writes: SORT/MERGE with RECORD VARYING DEPENDING ON, RELATIVE KEY
short: CONSTANT 项被 SORT/MERGE 隐式写入时该不该拒绝
state: todo
priority: low
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: [T1268]
claims: []
progress: 0
batch: -
---

## Brief

READ refuses the same (GUID-7F6B6B3B). From the code review of T1268: SORT USING F with RECORD VARYING DEPENDING ON a CONSTANT, SORT GIVING F with RELATIVE KEY a CONSTANT, ACCEPT ON EXCEPTION: run today; by the page?

## Log

## Time

## Result

## Notes for others
