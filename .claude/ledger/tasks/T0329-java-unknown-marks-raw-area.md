---
id: T0329
title: "Java: unknown SQL marks as marker characters checked on the raw area (names the group, stops where the interpreter stops)"
owner: java-engineer
priority: low
size: L
estimate_h: 7.0
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: [T0326]
claims: [crates/cobaltite-java runtime Cobol.java knownArea, CobolSql.java notKnown, codegen of EXEC SQL programs]
evidence: [Pro*COBOL Programmer's Guide 19, 8-20, 8-22]
updated: 2026-12-23
kind: code
phases: [study, design, code, unit]
---

## Brief

Design in tasks/T0326-java-checkunknown-names.md Result (or done/). Check Cobol.knownArea instead of text_of (which refuses decimals), keep SQLCA/ORACA numbers as areas, optionally a static taint analysis so only statements that can see unknown bytes get checks. Split before dispatch (L). Low priority: today Java already stops, only with the field name and at the MOVE.

## Time

## Log

- 2026-12-23 pm: created from T0326 Result.

## Result

## Notes for others
