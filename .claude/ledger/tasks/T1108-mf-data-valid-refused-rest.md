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
progress: 20
actual_min: 31
batch: 298
---

## Brief

The rows left by T1062 (its task file, rows left): ADDRESS OF PROGRAM, CHAIN with CHAINING, EXEC of a text-name, user functions, ANY LENGTH, external floating-point, four pointer usages without a known size, STR-059, 060, 095, DAT-284, and 11 rows which fail only compiled or in Java.

## Log
- 2026-12-30 PM: point 4: an item whose name is not found gives NULL and a warning at that place, once per name, in run, compiled and Java. Point 1: the letters follow T0997 (its point), coded after it.
- 2026-12-30 PM: the cut without arguments of CALL/INVOKE and GIVING is confirmed; the two existing defects are T1160. Code on the tree with T0886 and T1118; golden full as the grammar changes.
- 2026-12-29 PM: the check passed cause A with corrections (studies/T1108.md, "Checked"); cause C is T1152. This task is A alone.
- 2026-12-29 PM, decisions on studies/T1108.md: this task = causes A (ADDRESS OF PROGRAM) and C (EXEC of a text-name); B goes to T1001 with one point for ALPHABET EBCDIC and NATIVE"EBCDIC"; D is T1145, E is T1146, the rows failing only compiled or in Java are T1147; F: rows become `refused`, no page gives a size; C: a point for what no page tells, after the full search. A is based on T1118 and T0886.

- 2026-12-29 23:37 task-investigator: study started (studies/T1108.md); no code
- 2026-12-29 23:42 task-investigator: study written, studies/T1108.md; back to the PM for the cut (section 8). No code, state planned again.
- 2026-12-29 23:52 feasibility-checker: A PASS with corrections, C RETURN (full search first); studies/T1108.md, "Checked". No code.
- 2026-12-29 23:59 internal-designer: design of cause A started
- 2026-12-30 00:15 internal-designer: design committed (1718df9c9), 72 rows PGA-001 to 072; for the design review. No code.

## Time

- 2026-12-29 23:36 → 2026-12-29 23:42 task-investigator (study) (6 min)
- 2026-12-29 23:44 → 2026-12-29 23:52 feasibility-checker (study check, start from the first scratch file) (9 min)
- 2026-12-29 23:59 → 2026-12-30 00:15 internal-designer (16 min)
- 2026-12-30 00:20 → (open) internal-designer (return 1 of the design)

## Result

Design: `design/mf-program-address.md`, `design/cases/mf-program-address.tsv` (1718df9c9). Slice: SET and relation conditions. Left out, with the reason in "Known limits": arguments and GIVING, EVALUATE ... WHEN, prototype, national item, in Java items in conditions.

## Notes for others

- Java, existing defect: a pointer to a separate S which another program gives to M, where M contains an S: run calls the separate one, Java ends with "P is not among the programs" (`seen_from`, java calls.rs:449).
- `SET P TO ENTRY "MQCONN"` gives the address of the error procedure without a word that Cobaltite executes the routine only for a CALL.
- `EVALUATE P WHEN ADDRESS OF PROGRAM "S"` is an incomplete parse, though HRLHLHPDF60E allows it (WHEN: T1126).
- An item of category national as the name of a program is refused in CALL, TO ENTRY and here.
