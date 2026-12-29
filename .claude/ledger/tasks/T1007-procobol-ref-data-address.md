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

## Cases

Pages: Developer's Guide 26, 10.4.1, 10.4.2, 10.6.4; Programmer's Guide 10.2, 10-6. Each in run, compiled and Java. check, lint, graph: no change (the statement reads and writes the same names); looked at, not changed.

| place | cases |
|---|---|
| host variable of REF | parameter (PST-350, 351), record of LINKAGE with SET ADDRESS OF (354), WORKING-STORAGE (neighbour: as now), table (357), VARCHAR, item with a subscript whose index changes after SET, Local-Storage (356), BY CONTENT argument (356), EXTERNAL |
| item | DATA, INDICATOR, RETURNED_LENGTH (350, 352); DATA without REF is a copy (355); INDICATOR without REF is a value |
| statement which uses it | FETCH, EXECUTE with input (353), EXECUTE INTO, OPEN USING; DESCRIBE does not use the addresses |
| who | second CALL, caller after the CALL, after CANCEL, recursion |
| storage gone | refused before the statement does anything, message names the SET (356); a second SET puts it right (359) |
| not allowed | REF before TYPE, LENGTH (358): refused before the run |

## Log

## Time

- 2026-12-29 11:43 → (open) procobol-engineer (T1007, T0627 and T0665 together)

## Result

## Notes for others

### Research, 2026-12-29, 2

Rows PST-350 to 359 in design/cases/rules-to-code.tsv (t0997-mf-research, 1181c6cf5); evidence docs/evidence/sql.md#procobol-ref-data-address. The brief is right. Also wrong: REF DATA of a record of LINKAGE, then SET ADDRESS OF: the FETCH writes into the new area (PST-354); EXECUTE in the caller with an input descriptor stops too (PST-353). To refuse: an address whose storage is gone (PST-356).
