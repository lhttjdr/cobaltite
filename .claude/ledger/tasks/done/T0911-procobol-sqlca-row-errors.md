---
id: T0911
title: Pro*COBOL - SQLCA warnings and errors in a row of a host table
short: Pro*COBOL 状态区与行内错误
batch: 296
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0911-procobol-sqlca
branch: t0911-procobol-sqlca
depends: [T0870]
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-runtime/src/sql.rs, crates/cobaltite-description, crates/cobaltite-java/src/CobolDatabase.java, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/src/CobolDescription.java, crates/cobaltite-java/src/Unspecified.java, crates/cobaltite-rules, crates/cobaltite-interp/tests/sql, apps/cobaltite-cli/src/schema.rs, apps/cobaltite-cli/tests/oracle, apps/cobaltite-cli/tests/oracle-refused, apps/cobaltite-cli/tests/oracle-defects, apps/cobaltite-cli/tests/oracle.rs, vendor/oracle, vendor/odpic-sys, Cargo.toml, Cargo.lock, AGENTS.md, design, docs, crates/cobaltite-java/src/sharing.rs, crates/cobaltite-java/tests/sql.rs, crates/cobaltite-semantics/src/build.rs]
size: M
estimate_h: 5
progress: 100
actual_min: 372
commits: [20344cbcb, dcd85443f, debdb8dad, 0845060c4, 369fc56a9]
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S2, S3, S4, S9, R5, R8. Silent wrong results first (S4: rows before the failed one are lost). UPDATE and DELETE without WHERE: see point 3 of "Review 1" in the T0870 file. All fields of the SQLCA at a real database.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
"M" = measured with Oracle Database Free 23.26.4 through OCI, the client of SQLLIB (design/probes/procobol-sqlca). Pages: Programmer's Guide 10.2 unless named. All rows: run, compiled, Java.

Part F of Review 1
- C01 FETCH into tables of 2, rows 1-3 good, row 4 1/0: second FETCH -1476, SQLERRD(3) 3 (total), element 1 has row 3, element 2 as before; SQLSTATE 22012 | 7-6, 8-6, 8-24; M
- C02 COUNT(V) with NULLs by FETCH: SQLWARN0 and 2 W, SQLCODE 0, SQLSTATE 01003 | 8-9, 6-16, 8-22; M
- C03 GROUP BY into tables, full FETCH: SQLWARN2 W; the FETCH which ends with 1403: no flag, the client hides it | 8-9; M
- C04 INSERT ... SELECT SUM(V): page has W, client gives nothing: USQ115 refused when SQLWARN is looked at, blank at unguaranteed | 8-9; M
- C05 70000 into S9(4) COMP in row 2 of tables of 3: -1455, SQLERRD(3) 1, element 1 has row 1, SQLSTATE 22003 | 7-6, 8-24; M
- C06 next FETCH after C05: USQ117 refused; after CLOSE and OPEN it works | 7-6 silent; M (three different rows)
- C07 fewer host variables than columns: SELECT INTO, FETCH, method 3 (PREPARE, OPEN, FETCH), group item, tables: SQLWARN0 and 3 W, SQLCODE 0, first columns | 8-9
- C08 1/0 in row 1 with ORDER BY, with an aggregate, TO_NUMBER('x'): OPEN 0, first FETCH has the error, second FETCH -1002 | 5-9, 5-10; M with prefetch 0 (with 1 OCI has it at execute: noted)
R5, R8, S4, S9
- C09 COMP-3 S9(3)V99 and DISPLAY S9(3): 1000 gives -1457, item unchanged, SQLSTATE 22003 | 4-31, 8-24; M
- C10 65543 into S9(4) COMP: -1455, item has the low-order bytes (7); 1E19 into S9(18): unchanged; -1 into 9(4) COMP: -1455, unchanged | 4-31; M
- C11 columns before the failed one are set, those after not, indicator of the failed one unchanged | M
- C12 -5 into PIC 9(3) DISPLAY or COMP-3: refused with its own text (4-12 silent; type 153 not drivable, ORA-24353)
- C13 FETCH error in row 1, in row 3 of a table; SELECT INTO tables error in row 2: SQLERRD(3) 0, 2, 1, the rows before are in the tables | 7-6, 8-8; M
- C14 more host variables than columns: USQ116 refused, nothing stored | 8-9 against 9-17; M ORA-01007
S2, S3, points 2 to 5
- C15 CREATE PROCEDURE, FUNCTION, PACKAGE, BODY, TRIGGER, TYPE, FORCE VIEW, ALTER COMPILE not compiling: SQLWARN0 and 5 W, SQLCODE 0; blank after the next statement; valid CREATE none | 8-9, 6-16; M
- C16 the same by EXECUTE IMMEDIATE, by PREPARE and EXECUTE, and in a block | 8-9; M
- C17 WHENEVER SQLWARNING acts at SQLWARN2, 3 and 5 | 8-11
- C18 analytic function, COUNT(*), no NULL: no flag | M
- C19 UPDATE and DELETE without WHERE: USQ115 refused when SQLWARN is looked at, else runs; blank at unguaranteed; with WHERE no refusal | 5-8, 9-10, E-66 against 8-9; M no ORA-24348
- C20 the same with release 8.0: SQLWARN4 W; warnings of the database with 8.0: USQ115 | 8.0.5, 9-20, 9-25
- C21 SQLSTATE beside only SQLWARN3 or 5: USQ115 | Table 8-4 has no class
Also answers without a database
- C22 rows and an error in the answers: rows before are given with SQLERRD(3); `sqlwarn` 2 gives SQLSTATE 01003 | 7-6, 8-22

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 02:03 → 2026-12-29 04:09 procobol-engineer (126 min)
- 2026-12-29 04:16 → 2026-12-29 07:59 procobol-engineer (223 min, much of it waiting for loaded machines)
- 2026-12-29 08:05 → 2026-12-29 08:16 procobol-engineer (11 min, review 2, without a machine; the first part of T0912 is in it)
- 2026-12-29 08:21 → 2026-12-29 08:33 procobol-engineer (12 min, point 2 of the third look, without a machine)

## Log
- 2026-12-29 02:19 Rust side written and compiles; case table written after it (order wrong); Java next
- 2026-12-29 03:07 Related suites: rules, description and Java pass but for five tests of numbers too large (corrected, to run again). Rows of review points 6 to 21 corrected; FOR of 0 is told by 8.0.5, 10-12 (no rows), so PHV060 and PHV161 are defects. Each defect row has a program and a test which fails when it holds; design page written. Database suites to run again on the current sources (databases restarted 03:04)
- 2026-12-29 03:15 All-blank PIC N is stored as NULL, not as one blank (4-30): PHV186 is a defect, for T0912. Other findings of the database run corrected in the test programs; whole run again
- 2026-12-29 03:35 All related suites green, committed 20344cbcb (one commit: the test of the defects ties code, programs and table together, so D and E are in it)
- 2026-12-29 03:52 main (batch 291) merged, all of it run again and green, dcd85443f. Database user T0911 dropped, probe folders removed
- 2026-12-29 04:09 Precheck of debdb8dad ok (counts of the inventory corrected); new tests shown to fail on main
- 2026-12-29 07:59 Round 2 done, main bdf588081 merged, 0845060c4 and 369fc56a9. All 78 Oracle tests green, precheck ok
- 2026-12-29 08:16 Review 2, all points and the minor ones written, nothing built with cargo or run at a database, nothing committed: `~/.cobaltite/patches/batch294/t0911/t0911-review2-on-369fc56a9.patch` (also the work tree). Checked here only: javac of the runtime, rustfmt parses the Rust, `cobaltite check` of two of the new COBOL programs, the table (208 rows, 0 faults). See "To run after review 2".
- 2026-12-29 08:33 Point 2 of the third look, as the PM decided: nothing fetched ahead for FOR UPDATE and CURRENT OF, the database answers each FETCH; `out_of_sequence` is gone from Rust and Java. In Java executeQuery fetches row 1 itself, so such a cursor opens as a REF CURSOR of a block (`openedForUpdate`). Test `a_cursor_for_update_is_answered_by_the_database_3_16`, PHV-209 to 216. Patch `~/.cobaltite/patches/batch294/t0911/t0911-review3-on-369fc56a9.patch` (tree d7d481a89), nothing committed. Checked here only: javac, rustfmt parses, `cobaltite check` of the five new programs, 216 rows and 0 faults, the text step of precheck. The rest of precheck started a `cargo check` on the devbox by my mistake; stopped after about a minute and its target removed.
- 2026-12-29 10:03 Points 6 to 8 of the last review done, in join-sql/12-t0911-points-and-fixes.patch (on 11)
- 2026-12-29 10:48 `cursor_for_update` red, causes: (1) product: ODPI-C dropped each error of FETCH LAST (1403 instead of -1002, run and compiled), and gave a row in its buffer without asking the database; corrected in vendor/odpic-sys; (2) tests: an OPEN after a failed PREPARE (now -1003 by the rule of the join), FUANAMES without a whole SQLCA (not compiled), `java_command` started any class with a main (the never called FUANAMES, by order of the folder), and in the scroll test STOP RUN within the paragraph SHOW-IT. All 3 tests of the filter green at Oracle on the T0912 tree. For these alone: join-sql/15-t0911-cursor-for-update.patch (contained in 14)

## To run after review 2
Machine with Oracle; user of its own for the probe (`m1lib.py`/`ocilib.py` have T0911).
1. Measurements `design/probes/procobol-sqlca/m8.py` > `oci-8.txt` and `J8.java` > `jdbc-8.txt` (name them in the README of the probes and in PHV-203, 204, 209, 214, 215): FOR UPDATE with PREFETCH 0, 1, 2, 5 and 0 to 7 fetches; COMMIT, ROLLBACK, COMMENT, COMMIT in a block and in a procedure; ROLLBACK TO; an error in the select list and in the WHERE. The rows with PREFETCH=0 and those of the REF CURSOR are what run and Java do now.
   - PHV-214 (ROLLBACK TO a savepoint from before the OPEN) expects -1002 without a measurement, state `unsettled`: correct row and `fuasave` after it.
   - A FETCH after NOT FOUND and then COMMIT (7 fetches) is in no test: the client may answer NOT FOUND without asking. Add it with what m8 and J8 show.
   - The error in the WHERE at OPEN (PHV-215) rests on "locks the rows" of 3-16: confirm.
2. `cargo check --locked --workspace --tests` (0 warnings).
3. `-p cobaltite-cli --test oracle` with `--ignored`: `rows_which_an_open_fetches_ahead_14_26_5_13_usq121`, `no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`, `a_cursor_for_update_is_answered_by_the_database_3_16`, `flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115`, `the_units_of_plsql_which_a_program_makes_6_15_8_9`, `statements_on_a_closed_cursor_usq077`, the test with `failed_open` (texts over 32767 bytes, ORA-01461), `statements_of_pro_cobol`, `with_the_database_and_with_the_answers`, `in_java_with_the_database` (forupdate, hostcurs); then the whole suite once.
4. `-p cobaltite-description`, `-p cobaltite-rules`, `-p cobaltite-interp --test sql`, `-p cobaltite-java --test sql`; `-p cobaltite-cli` docs and design tests (`docs_contents`, the case tables); `tools/dev/precheck.sh`.
5. The new tests `untested`, `ahead1`, `fuablock`, `fuatwo`, `mviewtable`, `sumfirst` on 369fc56a9: they must fail there.
6. The Java tests of `raw-forupdate` in tests/oracle-sjis (JA16SJIS): such a query now opens in a block too.

## Result

C01 to C22 done in run, compiled and Java, but where the table says otherwise. Table: 186 rows (122 ok, 41 defect, 22 refused, 1 unsettled); points 1 to 23 of Review 1 of T0870 are answered in the rows, the design page and the probes.

New points: USQ115 (flags in doubt), USQ116 (more host variables than columns), USQ117 (FETCH after a number too large). 116 and 117 have no level which accepts them.

**Programs which ran and stop now** (by default, named in the user guide): a program which reads SQLWARN or has WHENEVER SQLWARNING and runs UPDATE or DELETE without WHERE, or a group function in INSERT, UPDATE, DELETE, MERGE (USQ115; `--unspecified USQ115=unguaranteed` runs it with blank flags). A compiled program stops there whichever flag it reads, also SQLWARN1 only; run and Java where it looks.

The new tests fail on the code of main 38415aaab: 9 of `--test sql`, the programs sqlrows, sqlwarn and sqlstate, and the 6 new refused programs, each run, compiled and in Java.

New defects found, for T0912/T0913, each with a program in tests/oracle-defects:
- PHV186, silent: PIC N of blanks only is stored as NULL, 4-30 has one blank.
- PHV060, PHV161: FOR of 0 is refused; 8.0.5 (10-12) says no rows are processed.
- PHV149: a cut text without an indicator in a host table is refused; 7-7 settles it (cut, SQLWARN1, counted).

The web search on USQ115 to 119, FOR 0 and P in a picture is in docs/evidence/sql.md; the refusals stay.

### Round 2 (the nine points of Review 1)

1. The limit is 8.1 (`release < 801`); tests with 8.0.5, 8.1.5 and 8.1.7.
2. Only the flags in doubt are marked: 0, 4, 5 (no WHERE), 0, 2 (group function). A look at SQLWARN1 goes on in run and Java, also in a copy of the flags. Compiled stays T0939; the guide says so.
3. Every group function of the SQL Language Reference counts, COUNT(*) and one with OVER do not; also at EXECUTE of a prepared statement and in EXECUTE IMMEDIATE.
4. With 8.0 the flags after a warning of the database are blank at `unguaranteed`; PREPARE of an UPDATE without WHERE sets SQLWARN4 in 8.0 and is in doubt from 8.1 on.
5. PREFETCH is followed (default 1 from 8.1 on, 0 before): an error or a warning of a row comes with the call which fetches its batch, measured through OCI with 0, 1, 2, 3 and 5 (design/probes/procobol-sqlca/oci-5.txt). ODPI-C sets the prefetch back to 0 after the execution: the vendored copy keeps it where it was set, so that later batches are fetched ahead in run and compiled too. Where the number is not told: new point USQ121.
6. Java stops for rows through DBMS_SQL only if the query has a group function, as USQ115 with its level; test at a JA16SJIS database. A view whose own query has the group function is not told (in the guide).
7. Guide: which flags, where each way stops, the message, two ways to write the statement, both run by the test; section "Rows fetched ahead"; anchors.
8. Table in the form of design/README.md, 199 rows, checked by design_cases; PHV-158 split (Java is PHV-197, refused); -1 into 9(4) COMP is PHV-199: refused, as no page gives an unsigned item a number below 0 (OCI gives ORA-01455 for UNSIGNED, but which type SQLLIB uses there is not told). FOR of 0: the comment in cases.rs names 8.0.5, 10-12.
9. TYPE, TRIGGER, VIEW, ALTER and dynamic text are USQ120, a block USQ115 (PHV-184, PHV-170, PHV-196).

**Programs which ran and stop or change now**, beside those above: with a database and the default PREFETCH=1 the error of the first row comes at OPEN, not at the first FETCH, and that of a later row with its batch; remedy `PREFETCH=0`. With a scrollable cursor, MEMFORPREFETCH other than 0, or both kinds of FETCH, such an error stops the program (USQ121). `CREATE TABLE ... AS SELECT` and `CREATE MATERIALIZED VIEW` with a group function are in USQ115 as INSERT is (OCI gives no warning for them, only JDBC: oci-7.txt); T0906's test of `sNUL` now accepts USQ115. NEXTVAL in the select list advances for the rows fetched ahead as well.

## Notes for others
- Patch for the join: ~/.cobaltite/patches/batch294/t0911/t0911-review3-on-369fc56a9.patch (in join-sql as 06-t0911.patch). m8.py ran: design/probes/procobol-sqlca/oci-8.txt, in the patch of T0912.
- T0939 (merge note, by order of the PM): it removes `marks_unknown()`, which this branch calls in description/sql.rs, so the marking branch must hold for compiled programs too. `not_known_part` in crates/cobaltite-native/src/sql.rs always refuses: add a `mark_not_known_part`, or a look at SQLWARN1 alone still stops. The rows PHV-098, 172, 177, 184, 189, 195, 196 and "Flags which are not known" of sqlca.md (en, zh, ja) say "stops at the statement" for compiled programs: whoever is merged second changes them.
- T0906: when it merges, `defects_with_the_database` fails for PHV122, 145, 166 and 169 on purpose: move these programs to tests/oracle and set the rows to ok. It conflicts with this branch in lib.rs, sql.rs, sql/oracle.rs, CobolDatabase.java, CobolSql.java and sqlca.md (three languages); both change the warning ORA-24344.
- main merges without a conflict since dcd85443f.
- Found, not changed here: a NUMBER with 39 or 40 digits, as the database gives for `SELECT 1 / 3 INTO :D`, is refused ("is no NUMBER of Oracle", oracle_number in sql/database.rs and in CobolDatabase.java; also on main since 731e88b72). Valid code refused: goes into T0912.
- sccache does not look at C libraries which a crate links: a change in a vendored C source was not in the build, also after cargo ran build.rs. vendor/odpic-sys now has a hash of its sources as a constant; vendored C elsewhere needs the same.
- Tests which run `cobaltite compile` without `native::options()` take the library next to cobaltite, which may be built without Oracle. Three in tests/oracle.rs corrected.

## Review 1 (RETURN)

T0911 at debdb8dad: **RETURN**. By reading only, nothing run. sql.rs = crates/cobaltite-description/src/sql.rs, CobolSql = crates/cobaltite-java/src/CobolSql.java. Points 1-8 are confirmed in code or pages; 9 is partly doubt.
1. **Silent wrong flag in 8.1.** `release < 810` (sql.rs:2730, 6405; CobolSql:6252, 10734) also covers 8.1.5-8.1.7, because `release_of` gives 801 for them. They get SQLWARN4 = W, but the 8.1.5 guide (8-25) says it is no longer in use. The test uses 805, which is no real release (cases.rs:7398); test 800 and 801. 8.1.5 (8-20 against 8-25) also contradicts itself on SQLWARN2/5, which docs/evidence/sql.md gives only for 8.0.
2. **Too much is stopped (your question).** Refusing by default is right for the flags in doubt, as the pages disagree. But sql.rs:6530ff marks the whole SQLWARN, so `run` and Java also stop at SQLWARN1 after UPDATE without WHERE, where it is known to be blank. Mark only 0, 4, 5 (group function: 0, 2); `not_known_part` exists. Compiled: T0939.
3. **Group functions, sql.rs:6461.** `INSERT ... SELECT COUNT(*)` is refused, though 8-9 exempts COUNT(*); analytic `SUM() OVER` too, though measured without a flag. Others (MEDIAN, STDDEV_POP, ...) pass silently, as does EXECUTE of a prepared `INSERT ... SELECT SUM`, while EXECUTE IMMEDIATE is refused.
4. **USQ115=unguaranteed with 8.0:** after a database warning the flags stay W (`flags_in_doubt` returns None), but registry and docs say blank. No test at that level. PREPARE of an UPDATE without WHERE sets and tells nothing in 8.0, though 8.0.5 (ch. 11, method 2) says to check SQLWARN there. PREPARE has no test in any release.
5. **PHV152, PHV180 `ok` (missed before, in my T0870 review):** PREFETCH defaults to 1 (10.2, 5-13, 14-26), and oci-3.txt has the error at the execution with prefetch 1. "At FETCH" is measured only for 0. Java now moves to that, and databases.md does not name the default. Make it unsettled or follow PREFETCH; oracle.rs:233 needs the same correction.
6. **Java refusal without test, code or level:** rows through DBMS_SQL (CobolSql:10731). With a JA16SJIS database, a LONG query in a program that reads SQLWARN now stops. Not in the user guide or the report. Such a query can hardly have a group function: narrow it.
7. **User guide:** sqlca.md:49 and unspecified-behaviour.md:1205 say the program stops "at the statement"; run and Java stop at the look. Missing: that compiled programs stop for SQLWARN1 alone, the message, and a tested example to copy (task-work rule). Valid tests had to be changed to keep running (datetime.cbl, rawcut.cbl). `#warnings-and-cut-texts` (sql.md:140, compatibility README:470) is a dead anchor: the heading is "Warnings and cut text".
8. **Table:** T0870 point 19 is not met (PHV158 is `ok` with Java `no`); the other 22 are. C10 (-1 into 9(4) COMP, noted as measured -1455) is refused in code, has no row, and the Result does not say so. cases.rs:768 says no page tells FOR 0, against PHV060.
9. **PHV184:** 8-9 names only PROCEDURE, FUNCTION, PACKAGE and PACKAGE BODY for SQLWARN5, and says to rely only on SQLCODE and SQLERRM after a block. TRIGGER, VIEW, ALTER and "in a block" rest on OCI alone: say so in row and docs, or add them to USQ115.
No fault found: rows before an error and the running total, ORA-01455/01457 with low-order bytes, SQLWARN2/3 on queries, USQ116/117 with their tests, Cargo.lock, vendor patch. en, zh and ja agree.
**Later:** web search for USQ115-117, merge with T0906, T0939. Proposed lines for cases.md: "a release limit is tested with the numbers `release_of` gives, on both sides"; "a measurement that depends on an option names the option's default".

### PM, 2026-12-29: overlap with T0909

T0909 (branch t0909-undefined) has `stopped_at` where T0911 has `before_error`, in the same functions; 13 files conflict. T0909 is merged first; then T0911 merges it and keeps one. Your rule that an answer with `rows` and a negative `sqlcode` counts its rows holds in both. The comment that SQLERRD(3) stays as it is after other errors is replaced by USQ118. T0933 runs DDL at PREPARE: whoever is merged later needs a case for SQLERRD(3) after PREPARE of CREATE TABLE AS SELECT.

## Review 2 (RETURN)

**T0911 at 369fc56a9, second review: RETURN**, for points 1 to 4. By reading only; nothing run.
The nine points of Review 1 are done. I found no difference between Rust and Java in the PREFETCH and USQ115 code, and the batches agree with `oci-5.txt`. en, zh and ja agree.

**Must fix**
1. **An error at OPEN stops the usual program, and the guide does not say so.** With PREFETCH=1 the first row's error comes at OPEN, so the cursor is not open. A program that does not test SQLCODE after OPEN is then stopped at FETCH (or CLOSE) by USQ077 (`sql.rs` `not_closed`: "it was not opened, or its OPEN failed"). On main it ran and got -1476 at FETCH. The guide's "Rows fetched ahead" (databases.md, three languages) names only the moved error, and the message does not name PREFETCH. The test avoids the case with `IF SQLCODE = 0 PERFORM FETCH-IT`. Add the case to the test (run, compiled, Java), and the stop, its message and the remedy to the guide.
2. **FETCH of a FOR UPDATE cursor after COMMIT can now give a row.** `databases.md:134` and 3-16 say ORA-01002. Input: OPEN, FETCH, FETCH (gets rows 2 and 3), COMMIT, FETCH. `to_database.rs:1009` lets it through; Java's `Ahead.next` returns row 3 from its buffer without asking the database, and OCI's buffer probably does too (not measured). OPEN, COMMIT, FETCH is the same with row 1. `forupdate.cbl` commits after one FETCH, when the buffer is empty, so it cannot show this. Measure both orders with OCI, for ROLLBACK too, then follow 3-16 or register a point; add rows, tests and the guide.
3. **PSU-029 contradicts USQ115.** It says CREATE MATERIALIZED VIEW with NULLs leaves SQLWARN blank, state `ok`, but the code and guide refuse the look by default; its test passes only because it now has `USQ115=unguaranteed`. Correct the row as PSU-028 was, and the comment above that test in `oracle.rs`, which says CREATE TABLE AS SELECT "is SQLWARN2 (8-9)".
4. **The remedy for group functions hides the warning.** After `SELECT SUM(V) INTO :N` and then INSERT, SQLWARN2 is set by the SELECT and blank after the INSERT; test `sumfirst` shows blank although V has a NULL. The guide must say to look at SQLWARN2 after the SELECT, and the example and test must do so.

**Your questions**
- **USQ115 for CREATE ... AS SELECT: the ground is enough.** 8-9 sets SQLWARN2 for ignored NULLs without limiting it to queries, and OCI does not tell, so neither W nor blank is certain. "Only JDBC warns" holds for the table only: for the materialized view neither does (evidence/sql.md), and `oci-7.txt` does not have it. Rest that case on 8-9.
- **PREFETCH (group 1): for the PM to decide.** 5-13 and 14-26 support "n rows at OPEN". The n + 1 rows per later batch, the lost good rows and the extra NEXTVAL are measured with OCI only, and the guide says no page tells which statement gets the error. design.md wants such behaviour as a point (refused by default, `measured` with a warning); here it is the silent default. Either register it or record why OCI counts as settled.

**Minor:** the guide should say that the inline `PREFETCH=0` must stand before the OPEN (5-13). USQ115 also catches CREATE MATERIALIZED VIEW ... ON PREBUILT TABLE, which may not execute its query (not checked).
**Not checked:** test results, golden full, NIST, the workspace, and the vendored ODPI-C beyond the prefetch change.
**For cases.md:** "rows held by the client: COMMIT, ROLLBACK and CLOSE while some are left"; "an error that moves to an earlier statement: the program that does not test there".

### PM decision, 2026-12-29 (after review 2)

Rows fetched ahead are no registered point. 5-13 and 14-26 state that n rows come at OPEN, and the rows are fetched by Oracle's own client and database, not by rules of ours. What is measured only (n + 1 rows in later batches, the extra NEXTVAL, the statement that gets the error of a later row) is told in the guide as measured with Oracle Database Free, and design/ records this reason. The reading after COMMIT and ROLLBACK (point 2) is different: 3-16 states a result, so it is followed or registered.

## Review 3 (RETURN)

T0911 third look: RETURN, for point 2 only. By reading; nothing compiled or run, and `m8.py` is still unmeasured.
1. **Passes.** USQ077 names PREFETCH and the ORA number, and `untested`, `unclosed` and `untestedok` go through run, compiled and Java. The guide has the stop, message and remedy in en, zh and ja.
2. **Must fix: FETCH of a FOR UPDATE cursor is not always ORA-01002.** `out_of_sequence` needs `ended_by`, which only COMMIT, ROLLBACK and DDL statements of the program set. After a COMMIT in a PL/SQL block or a procedure it calls, nothing is marked. Input: PREFETCH=1; OPEN; FETCH; FETCH; `EXECUTE BEGIN COMMIT; END; END-EXEC`; FETCH. The buffer still holds row 3: Java's `Ahead` gives it, OCI probably too, against 3-16. After REQUEST BEGIN/END the comment says "only the database tells", but a buffered row comes without asking it. Fetch nothing ahead for FOR UPDATE and CURRENT OF cursors (needs a decision, as 14-26 names no such exception), or ask the database whether the transaction still lives. Add rows, a test in three ways, and `m8.py` with a block.
   By reading, these are right in Rust and Java: several open cursors, COMMIT in another program (the session keeps the cursors), COMMIT at another connection (not closed), and an ordinary cursor. WITH HOLD with FOR UPDATE or CURRENT OF closes too. The test never has two cursors open at once and has no second program, second connection or WITH HOLD: add them.
3. **Passes.** PSU-029, its comment and PHV-208 agree with the code, and ON PREBUILT TABLE is out in both languages. SQL Language Reference 19 supports it ("to avoid the expense of executing the query").
4. **Passes.** `sumfirst` looks after the SELECT (W) and after the INSERT (blank), and the guide says so in en, zh and ja.
**Minor:** ROLLBACK TO a savepoint set before the OPEN also gives buffered rows. No page I read settles it; `m8.py` measures it, so add a row with the result.

### PM decision, 2026-12-29 (after the third look)

Nothing is fetched ahead for a FOR UPDATE cursor or one that CURRENT OF names: PREFETCH only saves round trips (14-26), and a row given after the transaction ended contradicts 3-16. The database then answers each FETCH itself, whatever ended the transaction. The guide says that an error of such a cursor comes at the FETCH of its row.

## Review 4

Pass by reading, subject to compile, Oracle and m8.py; points 6 to 8 (rows and tests) in `tasks/T0912-procobol-host-values.md`, last review.
