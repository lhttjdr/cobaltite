---
id: T1158
title: MF data descriptions the pages forbid: tables and RENAMES, VALUE and level 88, clauses, version rows (slices 2 to 5)
short: MF 手册禁止的数据写法：其余步骤
state: running
priority: high
size: S
estimate_h: 21
owner: runtime-engineer
worktree: ../koopa-rs-t1158-forbidden-2
branch: t1158-forbidden-2
depends: [T1063]
claims: []
progress: 0
batch: 302
---

## Brief

Slices 2 to 5 of studies/T1063.md. Decided: 5 = refuse a table DEPENDING ON in a fixed table without ODOSLIDE (TABLE-400, DAT-327 change); 6 = accept TYPEDEF at 77 (DAT-337 ok); 2 = refuse rows whose result only a message tells.

## Log
- 2026-12-30 12:44 task-investigator: study written, studies/T1158.md: 44 rows + 10 of VC 2.1 open; cut into slices of one rule, about 21 h; slice 1 = VALUE in or under REDEFINES; points in selfcheck/T1158-points.md.
- 2026-12-30 PM: DAT-074, 109, 414 (BLANK WHEN ZERO with USAGE, X, group) are done by T1157 and leave this task.

## Time
- 2026-12-30 12:26 → 12:44 task-investigator (study of T1158 and T0048 together, 18 min)
- 2026-12-30 12:49 → (open) runtime-engineer (slices 1 to 4, code)

## Result

## Notes for others

## Decisions of the PM, 2026-12-30 13:05
Batch 302: slices 1 to 4 of studies/T1158.md (each its own commit); the others stay in this task, 21 h in all. VALUE of a group with COMP items (DAT-139, 140, 333) is not refused: HRLHLHPDF40R tells the result. IBM (LR p. 225, 226): a line in found.md.
