---
id: T0739
title: OpenESQL through ODBC - WHERE CURRENT OF and CALL in dynamic SQL, DESCRIBE CURSOR, other FETCH forms, BEHAVIOR=UNOPTIMIZED, SQLCODE for a missing table
short: ODBC 其余写法
state: running
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
depends: [T0685]
---

## Brief

Refusals of valid code: `to_odbc.rs` 1799, `openesql.md` 467 (check first which of the list still hold), `done/T0539-*.md` line 58, `done/T0512-*.md` line 58, and USQ113 for a missing table in SQL Server and Db2 (`done/T0616-*.md` line 144).

## Time
- 2026-12-29 12:04 → (open) docs-writer

## Log

- 2026-12-26 18:40 pm: created from the pass of T0724.

## Result
