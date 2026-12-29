---
id: T0627
title: "Pro*COBOL: INSERT ... SET and BY NAME / BY POSITION (insert_set_clause, by_name_position_clause of SQL Language Reference 26)"
short: INSERT ... SET
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
depends: T0622
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), crates/cobaltite-parser/tests/sql_insert.rs
---

## Brief

Seen in T0622: these forms of INSERT are not in the grammar and were not looked into. Find from which version they exist and whether Pro*COBOL's own manual allows them in static SQL (its precompiler grammar may be older than the server), then add them by version or refuse with the page. Medium: only the newest database has them.

## Time

- 2026-12-29 11:43 → (open) procobol-engineer (T1007, T0627 and T0665 together)

## Log

- 2026-12-26 03:34 pm: created from the T0622 report.

## Result

## Notes for others
