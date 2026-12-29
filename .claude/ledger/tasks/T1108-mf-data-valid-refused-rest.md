---
id: T1108
title: MF: the rest of the valid data descriptions and program structure forms which are refused
short: 数据描述：合法写法被拒（其余）
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1108-address-of-program
branch: t1108-address-of-program
depends: [T1062, T1049]
claims: []
progress: 0
actual_min: 15
batch: 297
---

## Brief

The rows left by T1062 (its task file, rows left): ADDRESS OF PROGRAM, CHAIN with CHAINING, EXEC of a text-name, user functions, ANY LENGTH, external floating-point, four pointer usages without a known size, STR-059, 060, 095, DAT-284, and 11 rows which fail only compiled or in Java.

## Log
- 2026-12-29 PM: the check passed cause A with corrections (studies/T1108.md, "Checked"); cause C is T1152. This task is A alone.
- 2026-12-29 PM, decisions on studies/T1108.md: this task = causes A (ADDRESS OF PROGRAM) and C (EXEC of a text-name); B goes to T1001 with one point for ALPHABET EBCDIC and NATIVE"EBCDIC"; D is T1145, E is T1146, the rows failing only compiled or in Java are T1147; F: rows become `refused`, no page gives a size; C: a point for what no page tells, after the full search. A is based on T1118 and T0886.

- 2026-12-29 23:37 task-investigator: study started (studies/T1108.md); no code
- 2026-12-29 23:42 task-investigator: study written, studies/T1108.md; back to the PM for the cut (section 8). No code, state planned again.
- 2026-12-29 23:52 feasibility-checker: A PASS with corrections, C RETURN (full search first); studies/T1108.md, "Checked". No code.
- 2026-12-29 23:59 internal-designer: design of cause A started

## Time

- 2026-12-29 23:36 → 2026-12-29 23:42 task-investigator (study) (6 min)
- 2026-12-29 23:44 → 2026-12-29 23:52 feasibility-checker (study check, start from the first scratch file) (9 min)
- 2026-12-29 23:59 → (open) internal-designer

## Result

## Notes for others
