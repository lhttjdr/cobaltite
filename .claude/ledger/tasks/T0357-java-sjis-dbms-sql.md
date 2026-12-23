---
id: T0357
title: "Java at JA16SJIS: LONG columns and cursor-variable CHAR columns as exact bytes via DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE_LONG) returned as RAW"
owner: java-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0357-java-sjis-dbms-sql
branch: t0357-java-sjis-dbms-sql
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
updated: 2026-12-24 05:43
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time
- 2026-12-24 05:26 → (open) java-engineer

## Log

- 2026-12-24 pm: split from T0353.
- 2026-12-24 05:30 java-engineer: measured in the JA16SJIS DB (sqlplus): TO_REFCURSOR works after TO_CURSOR_NUMBER + DESCRIBE_COLUMNS; COLUMN_VALUE_LONG offset 0-based, gives 4182 exact; FETCH_ROWS after the end raises ORA-01002. Downloaded DBMS_SQL 19 page (reference README row + SHA256SUMS).
- 2026-12-24 05:43 java-engineer: code written (CobolDatabase: Dbms, dbmsConverted/dbmsFetched/dbmsRow, wrapper kind "Cursor", open() LONG route withLong/openedByDbms; remaining refusal narrowed), new program dbms-4182 (.out measured by run, .java.out), longcolumn/curvar .java.out removed, sql test dbms_sql_route_for_long_and_cursor_variables_t0357, docs java/input/compatibility en/zh/ja. Tests running. progress 60%.

## Result

## Notes for others
- 2026-12-24 05:25 pm: dispatched from t0353-java-sjis-rest 6d4a6680f.
