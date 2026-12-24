---
id: T0391
title: "PL/SQL interpreter: model CHARF host binds in blocks as CHAR(item bytes), like T0387"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0391-plsql-interp-charf-bytes
branch: t0391-plsql-interp-charf-bytes
depends: T0387
claims: crates/cobaltite-plsql/src/run.rs and its tests
---

## Brief

T0387 binds CHARF host tables and scalars in PL/SQL blocks as CHAR(n), n = item bytes (Pro*COBOL 19c 4.1.2.2, 6.6), with USQ048 for an over-long value. The interpreter still models a CHARF table as CHAR(2000) (cobaltite-plsql run.rs:10864, as noted in T0387). Make it follow T0387's binding and USQ048, and add tests that compare it with the database runs of T0387.

## Time

## Log

- 2026-12-24 pm: created from T0387's notes.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
