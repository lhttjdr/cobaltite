---
id: T0271
title: "Pro*COBOL: carry CHAR text as bytes (byte-valued Bind/Cell) instead of private-use escapes"
owner: procobol-engineer
priority: medium
size: L
estimate_h: 8.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0271-sql-byte-values
branch: t0271-sql-byte-values
depends: [T0252]
claims: [crates/cobaltite-description (Bind, Cell, sql.rs), interpreted, mock, cobaltite-plsql-base]
evidence: [T0252 review (tasks/T0252-…, Log 05:35)]
updated: 2026-12-23
---

## Brief

Replace the private-use escapes of T0252 by byte values from the Oracle back end (e.g. Value::Chars(Vec<u8>) / byte Bind), consumed by host_bytes, SQLDA and messages. Split into steps under 3.5 h before dispatch.

## Time

## Log

- 2026-12-23 pm: created.

## Result

## Notes for others
- 2026-12-23 pm note (from T0252 Open): COBALTITE_DATABASE_LOG writes escapes as private-use characters; byte values fix it.
