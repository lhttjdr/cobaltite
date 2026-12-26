---
id: T0685
title: OpenESQL - calls of PostgreSQL routines, points left from T0513
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
depends: [T0513]
actual_min: 0
progress: 0
started: 2026-12-26 17:31
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0685-postgresql-calls
branch: t0685-postgresql-calls
updated: 2026-12-26 17:31
---

## Brief

From the Result and the reviews of tasks/T0513-*.md. All give a visible error today, no wrong result:

1. A function cursor with no row or several rows at CLOSE is refused without a point code: search the pages, then register it or settle it.
2. A procedure and a function of one name, pg_temp, void functions, integer overloads with the same number of parameters, VARIADIC, pseudo-types, numbers inside an expression.

## Time
- 2026-12-26 17:31 → (open) procobol-engineer

## Log

- 2026-12-26 15:13 pm: created from T0513.
3. EXECSP with an INOUT parameter is refused: does OUT send the value? 4. P(INTEGER) beside P(TEXT) gives 42883.
5. First: with several fitting overloads the directions are not compared: CALL P(:X, :Y OUT), where PostgreSQL picks P(INOUT A NUMERIC, IN B NUMERIC), puts A into Y silently (high for this reason). 6. INOUT for a declared OUT sends the value: spaces for a NUMERIC, test it. 7. Style: import order at odbc/driver.rs:13, long doc line above :841.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
