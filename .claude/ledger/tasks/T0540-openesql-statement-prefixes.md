---
id: T0540
title: "OpenESQL: statement prefixes are not parsed"
owner: grammar-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0511
claims: crates/cobaltite-grammars/kg (EXEC SQL OpenESQL), parser tests, to_odbc.rs dispatch
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). OpenESQL statement prefixes (see the T0511 brief and the HRDBRHESQL pages) are not parsed yet. Grammar work: COBALTITE_GOLDEN=full, -p cobaltite-semantics -p cobaltite-interp; then execute them through ODBC or refuse with a test. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time

## Log

- 2026-12-25 pm: split from T0511.

## Result

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0540-openesql-grammar. One agent: T0546, T0540. to_odbc.rs shared with t0539 (different functions: describe/dispatch only).
