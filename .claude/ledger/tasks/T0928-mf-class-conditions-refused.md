---
id: T0928
title: Micro Focus - NUMERIC of binary and packed items, class conditions in WHEN, SET TO FALSE, 88 of BLANK WHEN ZERO; EXIT SECTION and GO TO without a name in Java
short: MF 被拒绝的条件写法
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0928-mf-conditions
branch: t0928-mf-conditions
depends: [T0927, T0915]
claims: []
size: M
estimate_h: 5
progress: 0
---

## Brief
Defects of the audit T0899, by number in its task file ("## Defects", with pages and programs); rows in design/cases/control-flow.tsv. Defects 7, 8, 9, 10 and 12; the 7 rows which only Java refuses. Defect 6 is in T0915.
Every corrected row changes from `defect` to `ok` in run, compiled programs and Java, with neighbour rows. Micro Focus only, unless another dialect's manual says the same.

## Cases

## Time
- 2026-12-29 11:33 → (open) runtime-engineer
- 2026-12-29 11:22 → 11:27 runtime-engineer

## Log

## Result

## Added by the PM

"Review 1" of T0899, points 7, 8, 13, 14: rows which only Java refuses are defects; COBCH0379 and COBCH0658; programs which run today and would stop with defect 12 are named in the guide.
