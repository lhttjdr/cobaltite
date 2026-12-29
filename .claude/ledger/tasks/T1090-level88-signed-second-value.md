---
id: T1090
title: Level 88 VALUE 1 -1 is read as a subtraction: valid code refused, and check says nothing
short: 条件名 VALUE 1 -1 被读成减法
state: review
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1086-b295
branch:
depends: [T0916]
claims: [crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-semantics]
progress: 85
batch: 295
---

## Brief

Found in T0916: two literals 1 and -1 after VALUE of a level 88 are read as the expression 1 - 1 in Micro Focus (constant expressions). Page of the VALUE clause and of constant expressions first: how are two literals told from an expression, by the space? All dialects; run, compiled, Java, check; golden.

## Log
2026-12-29 11:32 runtime-engineer: started, code only (no machine yet).
2026-12-29 11:37 runtime-engineer: a binary operator has a space after it (HRLHLPDF603S001), so 1 -1 is two literals in all dialects; an expression is only in format 1 of VALUE. Fixed in Cobol.kg alone. CTL-200 to 205 give the expected results with `run --grammars` of an old binary; compiled, Java and golden have not run. Patch `~/.cobaltite/patches/batch295/5-t1090.patch`, on 4-t1086. The defect was in every dialect, and `1 -1 THRU 0` did not parse.

## Time
- 2026-12-29 11:32 → 11:37 runtime-engineer

## Result

## Notes for others
- `01 N PIC S9 VALUE 1 1.` (two literals for a data item) is read as the VALUE of BS2000 in every dialect: only --strict tells it, and `run` starts without the value. cobc 3.2 refuses it.
