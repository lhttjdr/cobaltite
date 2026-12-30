---
id: T1142
title: MF user functions, slice 2: order of evaluation and points looked at in the run
short: MF 自定义函数：求值顺序
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0966]
claims: []
progress: 0
batch: 302
---

## Brief

Slice 2 (41 rows) of design/mf-user-functions.md, whose design passes with T0966. Code and tests of the rows which the page lists for the slice; its gate is opened.

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1142.md; points of slice 1, selfcheck/T1142-points.md. No code.

## Time

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1. Decision 1: until slice 2 the run stops at the end of a function that set another RETURN-CODE than the caller has. MUF-246 is settled by the page: design and row are corrected here. Rest: T1200.
