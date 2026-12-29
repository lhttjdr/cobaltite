---
id: T1108
title: MF: the rest of the valid data descriptions and program structure forms which are refused
short: 数据描述：合法写法被拒（其余）
state: planned
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree:
branch:
depends: [T1062, T1049]
claims: []
progress: 0
actual_min: 6
batch: 297
---

## Brief

The rows left by T1062 (its task file, rows left): ADDRESS OF PROGRAM, CHAIN with CHAINING, EXEC of a text-name, user functions, ANY LENGTH, external floating-point, four pointer usages without a known size, STR-059, 060, 095, DAT-284, and 11 rows which fail only compiled or in Java.

## Log
- 2026-12-29 PM, decisions on studies/T1108.md: this task = causes A (ADDRESS OF PROGRAM) and C (EXEC of a text-name); B goes to T1001 with one point for ALPHABET EBCDIC and NATIVE"EBCDIC"; D is T1145, E is T1146, the rows failing only compiled or in Java are T1147; F: rows become `refused`, no page gives a size; C: a point for what no page tells, after the full search. A is based on T1118 and T0886.

- 2026-12-29 23:37 task-investigator: study started (studies/T1108.md); no code
- 2026-12-29 23:42 task-investigator: study written, studies/T1108.md; back to the PM for the cut (section 8). No code, state planned again.

## Time

- 2026-12-29 23:36 → 2026-12-29 23:42 task-investigator (study) (6 min)

## Result

## Notes for others
