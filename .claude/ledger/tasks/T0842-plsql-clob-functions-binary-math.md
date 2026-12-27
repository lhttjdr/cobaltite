---
id: T0842
title: PL/SQL interpreter - LENGTH, INSTR and || of a CLOB, and math of binary numbers
state: planned
priority: medium
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
worktree:
branch:
depends: [T0840]
claims: []
commits: []
---

## Brief

From T0840: the refusals named in the docs that programs use most. The interpreter carries out LENGTH, INSTR and || of a CLOB, and the math of BINARY_FLOAT and BINARY_DOUBLE which it still refuses. Start with the list of what is refused in docs/evidence/plsql.md and in the messages of crates/cobaltite-plsql/src. The manual is the specification (PL/SQL Language Reference, SQL Language Reference); measure at both databases (AL32UTF8 and JA16SJIS) what it leaves open. What stays open is refused with a case. Docs in en, zh, ja.

## Time

## Log

- 2026-12-27 15:08 procobol-engineer: file written as the coordinator asked; the estimate is a first guess.

## Result

## Notes for others
