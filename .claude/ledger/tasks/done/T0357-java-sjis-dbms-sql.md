---
id: T0357
title: "Java at JA16SJIS: LONG columns and cursor-variable CHAR columns as exact bytes via DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE_LONG) returned as RAW"
owner: java-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 105
progress: 100
state: merged
worktree: ../koopa-rs-t0357-java-sjis-dbms-sql
branch: t0357-java-sjis-dbms-sql
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
commits: [852d8aaf4, e7c9e339e]
updated: 2026-12-24 10:23
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time
- 2026-12-24 05:26 → 06:10 java-engineer (44 min)
- 2026-12-24 06:14 → 06:20 java-engineer (review fixes, 6 min)
- 2026-12-24 06:10 → 06:14 reviewer (4 min)
- 2026-12-24 09:28 → 10:23 java-engineer (box run, review fixes finished, 55 min)

## Log

- 2026-12-24 pm: split from T0353.
- 2026-12-24 05:30 java-engineer: measured in the JA16SJIS DB (sqlplus): TO_REFCURSOR works after TO_CURSOR_NUMBER + DESCRIBE_COLUMNS; COLUMN_VALUE_LONG offset 0-based, gives 4182 exact; FETCH_ROWS after the end raises ORA-01002. Downloaded DBMS_SQL 19 page (reference README row + SHA256SUMS).
- 2026-12-24 05:43 java-engineer: code written (CobolDatabase: Dbms, dbmsConverted/dbmsFetched/dbmsRow, wrapper kind "Cursor", open() LONG route withLong/openedByDbms; remaining refusal narrowed), new program dbms-4182 (.out measured by run, .java.out), longcolumn/curvar .java.out removed, sql test dbms_sql_route_for_long_and_cursor_variables_t0357, docs java/input/compatibility en/zh/ja. Tests running. progress 60%.
- 2026-12-24 05:50 java-engineer: first run: java sql 175/175, oracle 10/10, oracle_sjis 2/220 runs differ (dbms-4182 Java with/without orai18n: LONG of row 1 NULL); longcolumn-4182 and curvar-4182 now equal in all 4 runs. Cause measured with sqlplus: COLUMN_VALUE_LONG gives no bytes of row 1 when row 2's LONG is NULL and FETCH_ROWS runs in another call than DEFINE_COLUMN_LONG (Oracle Free 23.26.4). Fix: LONG defined as VARCHAR2(32767) by DEFINE_COLUMN, COLUMN_VALUE with column_error; ORA-01406 (>32767 bytes) refused. Docs/tests updated. Rerun pending. progress 80%.
- 2026-12-24 06:08 java-engineer: green: check --workspace --tests 0 warnings; cobaltite-java all 23 binaries ok (sql 175); manual_pages 3/3; oracle 10/10; oracle_sjis 6/6 (55 programs x 4 runs). Committed 852d8aaf4. target/tmp and probe files on the box removed; ec2.md line removed (box left up: T0359 and merge-236 in use). progress 100%.
- 2026-12-24 06:14 reviewer: review of 852d8aaf4: no silent loss found in the tested paths; findings (untested refusals ORA-01406 and narrowed LONG refusal, actual_length unused, SQLERRMC with ORA-06512, PIC N refusal before FETCH_ROWS, DBMS cursor leak on error path) in the reviewer handoff.
- 2026-12-24 06:20 java-engineer: review fixes coded, UNCOMMITTED in the worktree (box terminated at 06:14, nothing built or run): (1) new programs longbig-4182 (40000-byte LONG made from a CLOB in PL/SQL; implicit CLOB->LONG insert unmeasured), longscroll-4182, longdate-4182, picn-long-4182, dbms-error-4182 (.cbl only; .out/.java.out must be measured with run first), PROGRAM_COUNT 60; (2) dbmsFetched returns :a<j> actual_length, dbmsRow refuses LONG when actual_length > 32767 or column_error = 1406, before taking bytes (whether COLUMN_VALUE raises ORA-01406 instead is unmeasured); (3) LONG into PIC N refused only after FETCH_ROWS found a row; LONG registered VARBINARY also for PIC N; (4) withoutBlockLines strips ORA-06512 lines for openedByDbms and dbmsRow errors (probe line in sql test); (5) executeBlock: converted cursors closed in finally unless registered; openedByDbms closes the cursor if reading its types fails; dbmsConverted got EXCEPTION WHEN OTHERS -> CLOSE_CURSOR; RAISE; replaced cursors go through new Jdbc.forget (closes a statement only if no kept cursor shares it). The pre-existing `was.statement != statement -> quietly(was)` in the opened loop of executeBlock (not mine, from before T0357) can close a statement that another kept cursor variable still uses; left as is, noted. Docs java.md en/zh/ja amended. Next with a box (Oracle runs under `flock /tmp/cobaltite-oracle.lock`): run the 5 programs with `cobaltite run` to write .out, write .java.out where Java refuses, then sql, check, oracle, oracle_sjis; commit.

- 2026-12-24 10:17 java-engineer: box new (no containers): made both Oracle DBs (oracle-db.sh, AL32UTF8 and JA16SJIS, under flock). Generated .out by run; program fixes: dbms-error (col-72 overflow of the CREATE FUNCTION line; ALTER SESSION NLS_LANGUAGE=AMERICAN for ASCII messages; second cursor with a user function), longbig (CLOB->LONG insert gave -22835 and a 40000-byte bind gives ORA-17157 in JDBC: now the LONG TEXT of USER_VIEWS of a view with a 40000-byte comment). Defect fixed: withoutBlockLines stripped every ORA-06512 line, also a user function's which OCI keeps; now only SYS.DBMS_SQL and unnamed-block lines (any language); sql probe extended; docs java.md en/zh/ja. .java.out: dbms-error (JDBC message format, documented T0323), longdate, longscroll, longbig (refusal on actual_length). oracle_sjis 6/6 green (60 programs x 4 runs). progress 90%.

- 2026-12-24 10:23 java-engineer: all related tests green (oracle_sjis 6/6, oracle 10/10, cobaltite-java ok, manual_pages 3/3, checks 0 warnings); committed e7c9e339e; target/tmp and gen dir on the box removed; ec2.md line removed (box left up, others in use). state review.

## Result

Commits 852d8aaf4 and e7c9e339e (review fixes) on t0357-java-sjis-dbms-sql. At a JA16SJIS-like database (RAW_ROUTE), Java:
- Query with a LONG column (all columns CHAR/VARCHAR2/LONG/NUMBER/FLOAT, no locator, not scrollable): opened in a block as REF CURSOR, made a DBMS_SQL cursor (TO_CURSOR_NUMBER GUID-C105E213), described (GUID-E7924792), defined (DEFINE_COLUMN GUID-7D8E4D94; texts and LONG as VARCHAR2(32767)); each FETCH one block (FETCH_ROWS, COLUMN_VALUE GUID-4BD2A96C), each text as UTL_RAW.CAST_TO_RAW, PIC N as TO_NCHAR; after NOT FOUND no more FETCH_ROWS (ORA-01002); CLOSE -> CLOSE_CURSOR. (CobolDatabase.withLong, openedByDbms, Dbms, dbmsRow)
- Cursor variable of a block: a local SYS_REFCURSOR of the wrap (kind "Cursor"), converted after the block (dbmsConverted); with other column types it goes back by TO_REFCURSOR (GUID-6006977D) and the old path (with its refusal) applies.
- Still refused: LONG > 32767 bytes (ORA-01406 in column_error), LONG of a scrollable cursor or beside other column types/locators, CHAR data of a cursor variable beside other column types (dbms-4182.java.out). DEFINE_COLUMN_LONG/COLUMN_VALUE_LONG deliberately not used (measured data loss, see Log 05:50).
- Tests: longcolumn-4182 and curvar-4182 now equal in all 4 runs (.java.out removed); new dbms-4182 (.out, .java.out); PROGRAM_COUNT 55; sql probe dbms_sql_route_for_long_and_cursor_variables_t0357.
- Docs java.md, input.md, compatibility.md en/zh/ja; reference/README.md row + SHA256SUMS line for oracle/plsql-packages-19/DBMS_SQL.html (file in the main checkout's reference/, untracked as all manuals).
- Paths beyond the claims: apps/cobaltite-cli/tests/oracle_sjis.rs (count, doc), docs, reference/README.md, reference/SHA256SUMS.

- Review fixes (e7c9e339e): LONG refused by actual_length > 32767 (tested with a real 40000+-byte LONG, the TEXT of USER_VIEWS: longbig-4182); LONG into PIC N refused only with a row (picn-long-4182); LONG of a scrollable cursor or beside a DATE refused (longscroll-4182, longdate-4182); SQLERRMC without the ORA-06512 lines of SYS.DBMS_SQL and of the runtime block, a user function's line kept as OCI keeps it (dbms-error-4182, JDBC message format in .java.out as documented in T0323); cursors closed on error paths. PROGRAM_COUNT 60.
- Tests (box 2026-12-24 10:20): oracle_sjis 6/6 (60 programs x 4 runs), oracle 10/10, cobaltite-java all binaries ok (sql 175), manual_pages 3/3, check --workspace --tests and cli --features oracle --tests 0 warnings.

Open: a LONG of more than 32767 bytes stays refused (would need COLUMN_VALUE_LONG, which lost data in the measured case); cursor variables mixing CHAR data with DATE/RAW/other types (DBMS_SQL route could define DATE etc. too, ~1 h). The pre-existing `was.statement != statement -> quietly(was)` in executeBlock may close a statement another kept cursor variable shares (not from T0357, untouched).

The Oracle containers on the new box (cobaltite-oracle, cobaltite-oracle-ja16sjis) were made by this session with tools/oracle-db.sh and stay.

## Notes for others
- 2026-12-24 05:25 pm: dispatched from t0353-java-sjis-rest 6d4a6680f.
- 2026-12-24 06:08 java-engineer: while my oracle_sjis ran, merge-236 also ran the Oracle suites against the same databases (same table names); my run passed, but parallel Oracle runs can collide.
- 2026-12-24 06:10 pm: 852d8aaf4 verified (trailer, clean); review dispatched.
- 2026-12-24 06:14 pm: review: fix before merge: tests for new refusals; actual_length check not only column_error; PIC N refusal only with a row; SQLERRMC strip ORA-06512; cursor leak. Sent back (box stopping; may need next box).
- 2026-12-24 06:19 pm: review fixes coded, uncommitted (5 new .cbl programs need .out from a box run). blocked: needs box (user approval pending).
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 10:24 pm: verified e7c9e339e; re-review dispatched.
- 2026-12-24 10:26 pm: re-review approve -> ready-to-merge; offered to batch 237 if its full test not started. Nits to T0358.
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
