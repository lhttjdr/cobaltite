---
id: T0601
title: "OpenESQL FOR cap: scope beyond FETCH/INSERT, SELECT INTO test, ODBC no-row warnings"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0576 T0580
claims: crates/cobaltite-description/src/sql.rs (row_count), crates/cobaltite-description/src/sql/to_odbc.rs (fetched_into_tables)
---

## Brief

Doubts from the T0576 review (tasks/done or tasks/T0576-openesql-fetch-tables-sqlerrd3.md, Result):
1. The FOR cap in `row_count` (sql.rs ~3044) applies to every OpenESQL statement with FOR (OPEN, UPDATE, DELETE), but the pages cited (HRDBRHESQL0K/0T/0I) speak of FETCH, INSERT, SELECT INTO. Check what the manual says for the others; limit the cap or refuse per the pages, with tests.
2. Add a test of FOR larger than the tables in SELECT INTO (HRDBRHESQL0T).
3. `fetched_into_tables` (to_odbc.rs ~1385) drops driver warnings on the call that returns no row: keep them as the other paths do, with a test.
Docs en/zh/ja; Java parity or NOT_YET with a reason.

## Time

## Log

- 2026-12-26 pm: created from the T0576 review doubts.

## Result

## Notes for others
- 2026-12-26 01:22 pm: note (T0580): BKDBDBHOSTU002 says FOR <= 0 processes no rows, but the code refuses n < 1 today: settle with the cap scope.
