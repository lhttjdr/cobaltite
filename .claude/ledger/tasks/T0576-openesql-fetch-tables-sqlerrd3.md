---
id: T0576
title: "OpenESQL FETCH into host tables: SQLERRD(3) is cumulative in sql.rs answered (HRDBRHESQL0I: rows of this FETCH only); then enable FETCH into tables"
owner: runtime-engineer
priority: high
size: S
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0576-openesql-fetch-tables
branch: t0576-openesql-fetch-tables
depends: T0512 T0559
claims: crates/cobaltite-description/src/sql.rs (answered, SQLERRD(3)), OpenESQL ODBC fetch, Java CobolSql
---

## Brief

From T0512 (tasks/T0512-openesql-host-tables-types.md, Result "Open"/Notes). HRDBRHESQL0I says SQLERRD(3) after a FETCH into host tables counts only the rows this FETCH got; the shared code makes it cumulative for OpenESQL with tables (answers and database). Fix at the source, then enable FETCH into tables (now refused by T0512). Research the SQLCODE of a short last batch (answers give 100, a database answer keeps 0): follow the page, or register a USQ point if none settles it. Tests naming the page; Java equal to run or refusing "not yet" before running; docs en/zh/ja (openesql.md, compatibility README).

## Time

## Log

- 2026-12-25 pm: created from the T0512 report.

## Result

## Notes for others
- 2026-12-25 22:13 pm: note from T0512 (tasks/T0512-…md): FOR larger than the host tables is refused by row_count in sql.rs before from_odbc runs; HRDBRHESQL0K/0T make FOR a maximum, so use the smaller of the two. Belongs here (sql.rs). New points from T0512 are USQ081–USQ088; next free after T0512 is USQ089.
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
- 2026-12-25 23:41 pm: dispatched from origin/main 91307ac59.
