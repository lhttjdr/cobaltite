---
id: T0907
title: PL/SQL interpreter with a database - failed blocks, territory, time zones, DDL, procedures of the database
short: PL/SQL 解释器连数据库
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0907-plsql-db
branch: t0907-plsql-db
depends: [T0659, T0906]
claims: [cobaltite-plsql, cobaltite-plsql-base, crates/cobaltite-description/src/sql/interpreted.rs]
size: M
estimate_h: 4
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 5, 6, 7, 8 and 11 of T0873 (task file, by number, with programs), all with `plsql = "interpreter"` and `connect`. 5 and 8 leave wrong data in the database: first. Each is compared with `plsql = "database"` on Oracle Database Free. Also: messages of cobaltite-plsql contain ids of ledger tasks; take them out.

## Time
- 2026-12-29 03:06 → (open) procobol-engineer

## Cases

## Log

## Result

## Added by the PM

Open points 2 to 5 of T0659 (its Result): NULL host variable in USING IN OUT of a nested block; `:1 := SYSDATE` with NLS_LANG US7ASCII; national binds of a fixed size; a RAW still too long at the end of a block.

## Added by the PM

From "Review 2" of T0570, "May follow" 1 to 4: LONG check before `grown` (32767), tests and rows for BULK COLLECT into fields, states of plsql-binds.tsv, two refusals where Oracle answers.

## From T0909

PLS-106: an OUT or IN OUT argument keeps its value after a subprogram ends with an exception; the PL/SQL Language Reference 23, chapter 9, calls it undefined. Use the point UPL002 of T0909.

## From T0906

The interpreter still gives an error, not the warning (SQLWARN0/5, SQLSTATE 01000, SQLCODE 0), for its own invalid unit.
