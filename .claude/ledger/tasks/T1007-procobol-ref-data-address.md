---
id: T1007
title: Pro*COBOL - REF DATA of a parameter is not kept as an address
short: Pro*COBOL：REF DATA 参数地址
state: planned
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree:
branch:
depends: [T0883, T0933]
claims: [crates/cobaltite-interp sql descriptors, CobolSql.java]
progress: 0
batch: 294
---

## Brief

SET DESCRIPTOR ... REF DATA = :P with P a parameter: a FETCH in a later CALL writes into that call's argument, and a FETCH by the caller after the CALL stops with "is used, but the program was called without it"; Java loses the value without a word. The address counts (guide, REF semantics of ANSI dynamic SQL: find the page). run, compiled and Java; REF INDICATOR and REF RETURNED_LENGTH too. Programs: ~/.cobaltite/patches/batch294/t1007/.

## Log

## Time

## Result

## Notes for others
