---
id: T1060
title: Pro*COBOL blocks behind a tab missed in IBM and GnuCOBOL
short: 制表符后的 EXEC SQL 可能漏掉
state: planned
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: [T0957]
claims: [crates/cobaltite-cobol (compiler_directives.rs)]
progress: 0
batch: 294
---

## Brief

Found by reading in T0957: exec_after in compiler_directives.rs counts characters, not columns, so an EXEC SQL block behind a tab may be missed where the dialect keeps tabs (IBM, GC). Try it first with a small program; count by columns as procedure_after does; rows and tests for each dialect.

## Log

## Time

## Result

## Notes for others
