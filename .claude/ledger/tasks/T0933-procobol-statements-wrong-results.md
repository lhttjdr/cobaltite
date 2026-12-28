---
id: T0933
title: Pro*COBOL statements - silent wrong results found by the audit
short: Pro*COBOL 语句静默错误
state: review
priority: high
size: M
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t0933-procobol-wrong-results
branch: t0933-procobol-wrong-results
depends: [T0897]
claims: [apps/cobaltite-cli/tests/oracle-statements, design/cases/procobol-statements.tsv, design/procobol-statements.md, "in sql.rs and CobolSql.java only: PREPARE, `prepared`, `opened_again`, `ansi_put_rows` and their neighbours", "PREPARE and a parse without execution in sql/to_database.rs, database.rs, oracle.rs, interpreted.rs and CobolDatabase.java", "docs/using/input: PREPARE, descriptors, SQL-02122", tools/oracle-db.sh, tools/oracle-pdb.sh, design/test-databases.md]
progress: 95
actual_min: 138
commits: [3a96c5475, 41a1cbd07]
updated: 2026-12-29 07:20
---

## Brief

FETCH of a NULL into an ANSI descriptor gives -1405 (PST103, PST109); PREPARE of a wrong text gives 0 (PST088); OPEN of a cursor AT :hv that is open at another connection gives 0 (PST122). The Java parameter which only SQL changes (PST150, 160, 161) belongs to T0883. Also try what the audit did not: that defect with FETCH, blocks, CALL ... INTO, GET DESCRIPTOR and CICS INTO (tell T0883 the result).

Details, programs and pages: "Defects" in tasks/T0897-audit-procobol-statements.md, rows of design/cases/procobol-statements.tsv (branch t0897-audit-procobol). Each row turns from `defect` to `ok` with its test in run, compiled and Java at Oracle Free; docs in three languages where users see it.

## Cases

Pages: Programmer's Guide 10.2 unless named. All rows: run, compiled, Java. Not yet in the table of design/.
- PST088 PREPARE of a wrong query and DML: the error at PREPARE (9-4, 9-14, C-5, E-55). To add: a wrong block of PL/SQL (to measure what a parse with unbound place-holders tells), SQLERRD(5), WHENEVER SQLERROR at the PREPARE, a text with place-holders and RETURNING which must stay 0, PREPARE without a connection.
- To add: EXECUTE, DESCRIBE and OPEN after a PREPARE which failed: ORA-01003 (Error Messages 19: "no associated parsed SQL statement", named calls DESCRIBE, EXECUTE, FETCH). Today such a program is refused ("the statement S1 is not prepared"); with the error moved to PREPARE, programs which go on after it would stop there, so this belongs to the same change.
- PST090 DDL: settled by older guides. Precompilers 1.8 chapter 10 and Pro*COBOL 8.0.3 chapter 11: "SQL data definition statements such as CREATE are executed when they are PREPAREd"; 9.0 to 26: "executed once the PREPARE is completed". So PREPARE executes it and commits, its error is that of PREPARE, and the EXECUTE of Method 2 does not run it again (inferred: else each CREATE by method 2 ends with ORA-00955). A second EXECUTE: no page found yet, search first.
- PST103, PST109 FETCH of a NULL into an item without INDICATOR: 0; GET DATA without INDICATOR -1405, SQLSTATE 22002 (10-13; SQL-02124 is only of EXEC TOOLS, Error Messages 19, 154-3). To add: DATA by value set before; an item with REF DATA without REF INDICATOR (10-6, to read: today -1405); UNSAFE_NULL=YES; FOR n.
- PST122 OPEN at another connection: SQL-02122, SQLSTATE 82117 (Table 8-4; Error Messages 10.2, 58-3; 19, 154-3), the cursor stays open at the first. To add: PREPARE of the statement of such a cursor (same message names PREPARE); MODE=ANSI, where SQL-02117 fits too: no page says which.

## Time

- 2026-12-29 04:22 → 2026-12-29 04:25 procobol-engineer (3 min)
- 2026-12-29 04:28 → 2026-12-29 05:38 procobol-engineer (70 min, T0954 from 05:22 in it)
- 2026-12-29 06:16 → 2026-12-29 06:17 procobol-engineer
- 2026-12-29 06:17 → 2026-12-29 07:20 procobol-engineer (63 min, T0954 in it)

## Log

- 2026-12-29 04:27 procobol-engineer: pages read, cases above; no code and no row written yet. Interrupted by the corrections of the lane (T0864).
- 2026-12-29 04:50 procobol-engineer: batch292 (d4d01286f) taken in; the Rust and Java code and the rows PST-180 to PST-193 are written, not run yet.
- 2026-12-29 04:50 procobol-engineer: for T0907: at 04:44:26 my run of tools/oracle-test.sh with COBALTITE_ORACLE_JA16SJIS=start on i-0df59ad9d056aa3b5 set PROCESSES of cobaltite-oracle-ja16sjis to 400 and started that instance again, while a run (pid 1289956, started 04:33) used its FREEPDB1; the guard saw no connected session. A failure of that run in JA16SJIS between about 04:44 and 04:46 (ORA-12514, ORA-01012, ORA-03113) can come from this: run it again before looking for a defect. The instance has 400 now and is not started again.
- 2026-12-29 05:36 procobol-engineer: at Oracle Free in the three ways: all rows of procobol-statements.tsv hold but PST-181, whose expected offset was corrected and then held (run on i-0df59ad9d056aa3b5, ended 05:07 and 05:21); `prepare_in_java_needs_dbms_sql_9_14` ok; interpreter SQL tests 341 of 342, the last one had a wrong option (corrected, not run). Not run yet: the whole suite `oracle`, tools/oracle-pdb-test.sh, cobaltite-java as a whole, `cargo check` for warnings, manual_pages, docs_contents, precheck. Nothing committed. State before T0954: `git show a53ccc2c5` (a commit of no branch; later corrections are in the worktree).
- 2026-12-29 05:36 procobol-engineer: PST-035 was a defect no more on batch292; its state is ok now.
- 2026-12-29 06:17 procobol-engineer: main bdf588081 (batch 292) taken into the uncommitted worktree, six docs files put together again; stash 776b33f20 has the state before. Waiting for a machine: none is named for this task, nothing was compiled since 05:30.
- 2026-12-29 06:58 procobol-engineer: committed 3a96c5475 (T0933) and 41a1cbd07 (points (a) to (d) of the review of T0864). On i-02ce7c4a7bf3fb690: `cargo check --workspace --tests` without warnings, interpreter SQL tests 341/341, manual_pages 3/3, docs_contents 3/3, design_cases 4/4, all rows PST08 to PST10, PST12, PST18, PST035, `prepare_in_java_needs_dbms_sql_9_14`, tools/oracle-pdb-test.sh task and task ja16sjis ok.
- 2026-12-29 07:20 procobol-engineer: precheck of 8e8f41761 ok (102 s, without T0911). `samples_of_the_guide` passes without testing where the guide is not found: only runs with COBALTITE_PROCOBOL_GUIDE=$HOME/ref/pro-cobol-12.1-programmers-guide-ja count.

## Result

- PREPARE parses at the database and executes DDL; -1003 after a failed PREPARE; SQL-02122; NULL into an ANSI descriptor. PST-088, 090, 103, 109, 122 are ok, PST-180 to 194 new, in run, compiled and Java at Oracle Free. 41a1cbd07 has points (a) to (d) of the review of T0864, and lets the stand-in cargo of oracle-pdb-test.sh leave out the build of cobaltite-native, which failed the script since batch 292.
- Not run: the whole suite `oracle` in one run (`COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh --no-fail-fast`), `-p cobaltite-description --features oracle`, and oracle-pdb-test.sh in the slot merge (TDB-22, 33, 34, 38). The first was begun on the state before the DESCRIBE correction and ended by me after about 15 of 75 tests, none of them failed until then.
- Rows of procobol-statements.tsv which wait for T0911: none; no row there with state `defect` is about SQLWARN or errors in a row of a table (those are in procobol-host-variables.tsv). With T0911 in the batch, run PST-088 to 122 and 180 to 200 again, as both change PREPARE's neighbours in sql.rs and CobolSql.java.
- For T0934: EXECUTE of a prepared statement with RETURNING ... INTO gives -925 (by reading, not run).

## Notes for others

- The code of all four defects is in crates/cobaltite-description (sql.rs: `ansi_put_rows`, `opened_again`, PREPARE; sql/to_database.rs: the arm of PREPARE; sql/database.rs and oracle.rs: a parse without execution), CobolSql.java, CobolDatabase.java and docs/using/input: all claimed by T0911 (running), and by T0912 after it. T0906 (review) changes the same files. By their diffs neither changes `ansi_put_rows`, `opened_again` or the arm of PREPARE; T0911 has one condition on PREPARE for the warnings, T0906 the detection of stored DDL, which PREPARE of DDL needs. A branch on top of both would do.

## Also here, from the review of T0897

PST088 and PST090 are one question: DDL is executed once the PREPARE is completed (G 9-4).
