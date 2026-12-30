---
id: T1145
title: Micro Focus: ANY LENGTH (valid, refused today)
short: MF：ANY LENGTH
state: running
priority: high
size: M
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 302
---

## Brief

Cause D of studies/T1108.md (DAT-260, 353): forbidden in an outermost program up to 4.0, allowed from 5.0. The full search comes first; cut it before the design (XL otherwise).

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1145.md; points of slice 1, selfcheck/T1145-points.md. No code.

## Time

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1, outermost programs from 5.0 on; ENTRY and OCCURS DEPENDING ON arguments stay refused. Rest: T1202.
