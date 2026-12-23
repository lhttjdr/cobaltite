---
id: T0357
title: "Java at JA16SJIS: LONG columns and cursor-variable CHAR columns as exact bytes via DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE_LONG) returned as RAW"
owner: java-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0357-java-sjis-dbms-sql
branch: t0357-java-sjis-dbms-sql
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
updated: 2026-12-24 05:26
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time
- 2026-12-24 05:26 → (open) java-engineer

## Log

- 2026-12-24 pm: split from T0353.

## Result

## Notes for others
- 2026-12-24 05:25 pm: dispatched from t0353-java-sjis-rest 6d4a6680f.
