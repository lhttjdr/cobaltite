---
id: T1142
title: MF user functions, slice 2: order of evaluation and points looked at in the run
short: MF 自定义函数：求值顺序
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1142-functions
branch: t1142-functions
depends: [T0966]
claims: []
progress: 40
batch: 302
---

## Brief

Slice 2 (41 rows) of design/mf-user-functions.md, whose design passes with T0966. Code and tests of the rows which the page lists for the slice; its gate is opened.

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1142.md; points of slice 1, selfcheck/T1142-points.md. No code.

## Time

- 2026-12-30 13:16 → (open) internal-designer

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1. Decision 1: until slice 2 the run stops at the end of a function that set another RETURN-CODE than the caller has. MUF-246 is settled by the page: design and row are corrected here. Rest: T1200.
- 2026-12-30 pm: decisions after the feasibility: R by reference before it has a value: refused at the CALL as today, with the remedy (MOVE to R first). MUF-104: refused only in the run, as MUF-103. The points P11 to P15 of selfcheck/T1142-points.md correct the study.
- 2026-12-30 pm: with CALL in a function, its argument is given away: row SHS-069 of design/shared-storage.md becomes a stop then (T1127).
