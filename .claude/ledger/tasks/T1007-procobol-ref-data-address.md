---
id: T1007
title: Pro*COBOL - REF DATA of a parameter is not kept as an address
short: Pro*COBOL：REF DATA 参数地址
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
depends: [T0883, T0933]
claims: [crates/cobaltite-interp sql descriptors, CobolSql.java]
progress: 0
batch: 295
---

## Brief

SET DESCRIPTOR ... REF DATA = :P with P a parameter: a FETCH in a later CALL writes into that call's argument, and a FETCH by the caller after the CALL stops with "is used, but the program was called without it"; Java loses the value without a word. The address counts (guide, REF semantics of ANSI dynamic SQL: find the page). run, compiled and Java; REF INDICATOR and REF RETURNED_LENGTH too. Programs: ~/.cobaltite/patches/batch294/t1007/.

## Log

## Time

- 2026-12-29 11:43 → (open) procobol-engineer (T1007, T0627 and T0665 together)

## Result

## Notes for others

### Research, 2026-12-29, 2

Rows PST-350 to 359 in design/cases/rules-to-code.tsv (t0997-mf-research, 1181c6cf5); evidence docs/evidence/sql.md#procobol-ref-data-address. The brief is right. Also wrong: REF DATA of a record of LINKAGE, then SET ADDRESS OF: the FETCH writes into the new area (PST-354); EXECUTE in the caller with an input descriptor stops too (PST-353). To refuse: an address whose storage is gone (PST-356).
