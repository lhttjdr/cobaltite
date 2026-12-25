---
id: T0580
title: "OpenESQL host tables in EXECUTE, OPEN and CALL; VARBINARY; hex COMP-1/2 parameter test"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0580-openesql-tables-exec
branch: t0580-openesql-tables-exec
depends: T0512 T0576
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), docs/using/input/openesql.md
---

## Brief

Left open by T0512 (tasks/T0512-openesql-host-tables-types.md, Result/Open): host tables used in EXECUTE, OPEN and CALL, VARBINARY columns, and no test for hexadecimal COMP-1/COMP-2 parameters. Valid MF OpenESQL code is refused today, so high. Find the MF pages first (OpenESQL host arrays, HRDBRHESQL0K/0T and neighbours), then implement or refuse with page; ODBC tests via odbc-test.sh; Java equal or refused as not yet; docs en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-25 pm: created from T0512's report.

## Result

## Notes for others
- 2026-12-26 00:40 pm: dispatched from origin/main 38dfd64b1.
