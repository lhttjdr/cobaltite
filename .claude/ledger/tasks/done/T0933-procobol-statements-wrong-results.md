---
id: T0933
title: Pro*COBOL statements - silent wrong results found by the audit
short: Pro*COBOL 语句静默错误
state: merged
priority: high
size: M
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t0933-procobol-wrong-results
branch: t0933-procobol-wrong-results
depends: [T0897]
claims: [apps/cobaltite-cli/tests/oracle-statements, design/cases/procobol-statements.tsv, design/procobol-statements.md, "in sql.rs and CobolSql.java only: PREPARE, `prepared`, `opened_again`, `ansi_put_rows` and their neighbours", "PREPARE and a parse without execution in sql/to_database.rs, database.rs, oracle.rs, interpreted.rs and CobolDatabase.java", "docs/using/input: PREPARE, descriptors, SQL-02122", tools/oracle-db.sh, tools/oracle-pdb.sh, design/test-databases.md]
progress: 100
actual_min: 157
commits: [3a96c5475, 41a1cbd07]
updated: 2026-12-29 12:48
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
- 2026-12-29 07:27 → 07:39 procobol-engineer, the corrections of Review 1
- 2026-12-29 07:43 → 07:50 procobol-engineer, the corrections of Review 2

## Log

- 2026-12-29 04:27 procobol-engineer: pages read, cases above; no code and no row written yet. Interrupted by the corrections of the lane (T0864).
- 2026-12-29 04:50 procobol-engineer: batch292 (d4d01286f) taken in; the Rust and Java code and the rows PST-180 to PST-193 are written, not run yet.
- 2026-12-29 04:50 procobol-engineer: for T0907: at 04:44:26 my run of tools/oracle-test.sh with COBALTITE_ORACLE_JA16SJIS=start on i-0df59ad9d056aa3b5 set PROCESSES of cobaltite-oracle-ja16sjis to 400 and started that instance again, while a run (pid 1289956, started 04:33) used its FREEPDB1; the guard saw no connected session. A failure of that run in JA16SJIS between about 04:44 and 04:46 (ORA-12514, ORA-01012, ORA-03113) can come from this: run it again before looking for a defect. The instance has 400 now and is not started again.
- 2026-12-29 05:36 procobol-engineer: at Oracle Free in the three ways: all rows of procobol-statements.tsv hold but PST-181, whose expected offset was corrected and then held (run on i-0df59ad9d056aa3b5, ended 05:07 and 05:21); `prepare_in_java_needs_dbms_sql_9_14` ok; interpreter SQL tests 341 of 342, the last one had a wrong option (corrected, not run). Not run yet: the whole suite `oracle`, tools/oracle-pdb-test.sh, cobaltite-java as a whole, `cargo check` for warnings, manual_pages, docs_contents, precheck. Nothing committed. State before T0954: `git show a53ccc2c5` (a commit of no branch; later corrections are in the worktree).
- 2026-12-29 05:36 procobol-engineer: PST-035 was a defect no more on batch292; its state is ok now.
- 2026-12-29 06:17 procobol-engineer: main bdf588081 (batch 292) taken into the uncommitted worktree, six docs files put together again; stash 776b33f20 has the state before. Waiting for a machine: none is named for this task, nothing was compiled since 05:30.
- 2026-12-29 06:58 procobol-engineer: committed 3a96c5475 (T0933) and 41a1cbd07 (points (a) to (d) of the review of T0864). On i-02ce7c4a7bf3fb690: `cargo check --workspace --tests` without warnings, interpreter SQL tests 341/341, manual_pages 3/3, docs_contents 3/3, design_cases 4/4, all rows PST08 to PST10, PST12, PST18, PST035, `prepare_in_java_needs_dbms_sql_9_14`, tools/oracle-pdb-test.sh task and task ja16sjis ok.
- 2026-12-29 07:20 procobol-engineer: precheck of 8e8f41761 ok (102 s, without T0911). `samples_of_the_guide` passes without testing where the guide is not found: only runs with COBALTITE_PROCOBOL_GUIDE=$HOME/ref/pro-cobol-12.1-programmers-guide-ja count.
- 2026-12-29 07:39 Review 1 corrected, uncommitted and untested (waits for a machine; only `javac` of the runtime and the check of rows were run). Patch: `~/.cobaltite/patches/t0933/review1.patch` on 8e8f41761, has T0954 too.
  1. EXECUTE or OPEN of a prepared DDL at another connection is refused, nothing sent (PST-202, 203). No page says what it gives; one report on the web has SQL-02122 for an EXECUTE elsewhere (docs/evidence/README.md).
  2. The first EXECUTE after PREPARE of DDL is 0 (Example 2 of DBMS_SQL); a second one is the point USQ122: default stops, `measured` does nothing (PST-187, 201). The list of changes is a table of nine lines, each with a program (PST-194, 187, 213, 201, 184, 214, 212, 215, 205, 195).
  3, 4. sql.md in three languages; search records for SQL-02117/02122, REQUEST BEGIN/END, FETCH after a new PREPARE, USQ122.
  5. PREPARE which ends after RELEASE or without a connection marks its statement (PST-204); blocks with mock and interpreter are -1012 (`prepare_of_a_block_without_a_connection_3_1`).
  Doubt confirmed by reading: the old rows stayed. FETCH after a new PREPARE, or after an OPEN with an error (static cursors too), is refused until a good OPEN (PST-205 to 207, `fetch_after_the_statement_is_prepared_again_c_6`).
  Minor: `<id>.quiet` names the ways without the warning, all others must warn; TDB-39; the SQLSTATE of the four answers was needless and is out; PST-208 to 211, 216.
  To see at the run: PST-033 `.quiet` (compiled, java) and the warnings of PST-181, 187, 190, 204 are what I expect, not seen.
- 2026-12-29 07:50 procobol-engineer: the five points of Review 2 and the two minor ones are written, not committed: ~/.cobaltite/patches/t0933/review2.patch (whole change on 8e8f41761; replaces review1.patch). Checked: javac of the runtime, the form of the table (170 rows). Rust not compiled, nothing run. New rows PST-217 to 220; PST-210 is refused now (USQ122). CLOSE after a failed second OPEN is USQ077 too. Waits for a pool machine with Oracle.
- 2026-12-29 12:48 PM: closed, in main with f677f3e98.

## Result

- PREPARE parses at the database and executes DDL; -1003 after a failed PREPARE; SQL-02122; NULL into an ANSI descriptor. PST-088, 090, 103, 109, 122 are ok, PST-180 to 194 new, in run, compiled and Java at Oracle Free. 41a1cbd07 has points (a) to (d) of the review of T0864, and lets the stand-in cargo of oracle-pdb-test.sh leave out the build of cobaltite-native, which failed the script since batch 292.
- Not run: the whole suite `oracle` in one run (`COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh --no-fail-fast`), `-p cobaltite-description --features oracle`, and oracle-pdb-test.sh in the slot merge (TDB-22, 33, 34, 38). The first was begun on the state before the DESCRIBE correction and ended by me after about 15 of 75 tests, none of them failed until then.
- Rows of procobol-statements.tsv which wait for T0911: none; no row there with state `defect` is about SQLWARN or errors in a row of a table (those are in procobol-host-variables.tsv). With T0911 in the batch, run PST-088 to 122 and 180 to 200 again, as both change PREPARE's neighbours in sql.rs and CobolSql.java.
- For T0934: EXECUTE of a prepared statement with RETURNING ... INTO gives -925 (by reading, not run).

## Notes for others

- The code of all four defects is in crates/cobaltite-description (sql.rs: `ansi_put_rows`, `opened_again`, PREPARE; sql/to_database.rs: the arm of PREPARE; sql/database.rs and oracle.rs: a parse without execution), CobolSql.java, CobolDatabase.java and docs/using/input: all claimed by T0911 (running), and by T0912 after it. T0906 (review) changes the same files. By their diffs neither changes `ansi_put_rows`, `opened_again` or the arm of PREPARE; T0911 has one condition on PREPARE for the warnings, T0906 the detection of stored DDL, which PREPARE of DDL needs. A branch on top of both would do.

## Also here, from the review of T0897

PST088 and PST090 are one question: DDL is executed once the PREPARE is completed (G 9-4).

## Review 1 (RETURN)

**Verdict: T0933 return. T0954 return.**
The core holds against the pages I read (9-4, 9-14, 11-22, 11-25, 8-9, 3-5/3-6; Error Messages 10.2 and 19 for ORA-01003, SQL-02117, SQL-02122; Precompilers 1.8 ch. 10; 8.0.3 ch. 11). Rust and Java have the same structure. "Old binary" is the main checkout's `target/debug` build of 12-29 00:53, older than the base. The new code was only read.

Paths are below /home/demo/Workspaces/koopa-rs-t0933-procobol-wrong-results.

Must fix, T0933

1. **EXECUTE of a prepared DDL at another connection gives 0 and does nothing** (by reading). `crates/cobaltite-description/src/sql.rs`, end of `not_parsed` (`defined.contains(&key)`), and `notParsed` in CobolSql.java. The mark has no database.
   - Input: `AT :DBN DECLARE S1 STATEMENT`; DBN="DB1"; PREPARE S1 FROM 'TRUNCATE TABLE T'; DBN="DB2"; EXECUTE S1.
   - Before, it truncated at DB2. Now SQLCODE is 0 and DB2 is untouched. OPEN takes the same path.
   - Compare with `prepared_at`. Where they differ, execute or refuse, with a row.

2. **"Programs this changes" (docs/using/input/databases.md, en/zh/ja) is incomplete.** Missing:
   - OPEN at another connection without CLOSE. The old binary gives 0 with MODE=ORACLE (now -2122) and -2117 with MODE=ANSI (now refused, the program stops). The new results are only in a bullet, not as a change; no old result and no remedy (CLOSE first).
   - A DDL prepared once and executed several times (TRUNCATE in a loop). It now runs once, and every EXECUTE gives 0. The list names only "executes it later, or not at all".
   - `AT DB1 DECLARE C1 CURSOR FOR S1` with a PREPARE that has neither AT nor DECLARE STATEMENT. The text is now parsed at the default connection: -1012 or -942, then -1003 at OPEN. 9-21 requires DECLARE STATEMENT, but such programs ran.
   - FETCH of a NULL into an ANSI descriptor: -1405 before, 0 now. sql.md has only the new rule.
   - Only the first bullet of the list has a tested example (PST-194).

3. **docs/using/input/sql.md:842 (zh and ja :652) contradicts the new behaviour.** "OPEN of an open cursor" still says it opens again with MODE=ORACLE and is SQL-02117 with the ANSI modes. The exception for another connection is missing.

4. **No search record for the new "no page says" refusal** of OPEN with MODE=ANSI at another connection (PST-192). docs/evidence/README.md names SQL-02122 only as a source, not the question 02117 against 02122 or where it was searched. evidence.md asks for that before a refusal. The same goes for "may have closed the cursor" (REQUEST BEGIN/END).

5. **The table row "Any, without a connection: -1012, -1012" is not true everywhere.**
   - After COMMIT RELEASE with `--unspecified USQ067=unguaranteed`: PREPARE S2 is -1012, then EXECUTE S2 stops with "the statement S2 is not prepared" (run with the old binary). The new code keeps this by reading: `logged_off` ends the PREPARE before `unparsed` is set, and EXECUTE looks up the text first. PST-184 covers only "never connected".
   - With `plsql = "mock"` or `"interpreter"`, PREPARE of a block without a connection gives 0 (`other` is None in to_database.rs).

Must fix, T0954

6. **DESCRIBE of a non-query rests on a test that can pass without testing.** PST-200 is only in `samples_of_the_guide` (apps/cobaltite-cli/tests/oracle.rs:1450), which prints "skipped" and returns when the guide is missing.
   - PST-091 should have caught ORA-24333 but was `ok` on main. It shows only SQLDFND, which nothing sets before, and never SQLCODE.
   - Set SQLDFND to 9 before the DESCRIBE and display SQLCODE. Add an own program for DESCRIBE OUTPUT into an ANSI descriptor.

7. **A text whose first word is unknown counts as "no query"** (by reading). `executed_by_open` in sql.rs, `executedByOpen` in Java.
   - Input: `cobaltite sql` with `MOVE W TO Q(1:10)`, W an unknown LINKAGE item, " A FROM T" after it, then PREPARE, OPEN, CLOSE.
   - The old binary stops at OPEN: "only part of the text of the statement is known". Now OPEN becomes EXECUTE, `not_known` lets it go on, and the cursor is not marked open. The next FETCH or CLOSE is then refused as "not open" (USQ077), a misleading message.
   - The same happens for `DELETE ... <unknown>` followed by CLOSE.
   - Keep the refusal when the text contains PART, with a test.

Before the merge (not run, by the task's own Result)

8. The whole `oracle` suite, `cobaltite-description --features oracle`, and `oracle-pdb-test.sh merge`. PREPARE now reaches the database in some 25 programs of tests/oracle. TDB-38 is new and `ok` but was never run.

Minor

- oracle.rs, `warned` in `statements_of_pro_cobol`: now applies to all three ways, and `result == wanted || warned` also passes when no way warns. PST-181 and PST-190 cannot fail on a lost warning. Pin which way warns.
- oracle-pdb-test.sh: the stand-in `cargo` returns 0 for every `build`, so nothing tests that a failed build of cobaltite-native ends oracle-test.sh with 1. The script does have `|| exit 1`. Let FAKE_FAILS reach `build`, with a row. I found no other place where the script changes hide a failure; the lock order is sound.
- crates/cobaltite-interp/tests/sql/cases.rs: four existing answers with -942 got `sqlstate = '42000'` (two in the SQLERRD(5) test, one each in the ORACA and closed-cursor tests). The old binary takes -942 without it in an SQLCA program. Say why; if it is needed now, existing description files stop, and that is an effect to tell.
- No rows for: WHENEVER at -1003 and -2122 (PST-182 has only PREPARE); a failed PREPARE in a contained program with EXECUTE in another; CONTEXT USE between them; the DDL mark after COMMIT with MODE=ANSI or RELEASE_CURSOR=YES (9-4 and the Method 2 text ask for a new PREPARE there).
- The guide does not say under "changes" that OPEN of a non-query used to be refused at a database, nor that with answers it now takes the answer of EXECUTE.
- ja: プレースホルダ in the compatibility page, プレースホルダー in databases.md.

Doubts, not confirmed

- C1 is open for a query; S1 is prepared again with an error, or as an INSERT that fails at OPEN. OPEN gives -1003 or the error, but the old `Open` entry stays, so a FETCH may still return rows of the old query. No row and no page.
- PST-189: at the default level the refusal comes after the database has made the procedure. EXECUTE IMMEDIATE does the same.

Checked and in order

- -1003 with SQLSTATE 24000; 82117 for SQL-02122; the mock without `connect` (PREPARE takes its answer, EXECUTE of DDL still needs one).
- REF DATA against DATA by value, UNSAFE_NULL, FOR n; DDL without place-holders, ALTER SESSION, private temporary tables.
- FETCH after a non-query OPEN is refused at its place in all three ways. It is not a registered point, so there is no other level to test. PST-189/190 cover USQ120 at the default and at `measured`.
- No vendor comparison; no Cargo.toml change in the three commits; zh and ja changed with en.

Not checked

- Nothing was built or run from the branch; no Oracle and no pool. The measured tables in docs/evidence were not repeated.
- Table 8-4, 10-6, 10-12 and 10-13 were taken from the citations. The Pro*C 19 quote and the sample `.out` files were not compared with the guide.

Proposed lines for cases.md

- A mark on a prepared statement or cursor (failed, executed, freed): try it with AT :host-variable changed between the two statements.
- A statement that now does nothing the second time: run it in a loop, and name that in the guide.
- A row for DESCRIBE shows SQLCODE beside the count, and the count has another value before.
- A test that skips when a file is missing cannot be the only test of a row.
- A decision by the first word of a text: try a text whose beginning is unknown (`cobaltite sql`).
- A statement that ends early (logged off, not connected): are the marks of the normal end set too?
- A stand-in program in a script test that ignores a call: is the failure of that call still tested?

## Review 2 (RETURN)

T0933 / T0954, round 2 (uncommitted corrections on 8e8f41761). By reading only; nothing compiled or run.

**Verdict: both return, for five small points.** The core is right. Round 1 points 1 to 7, the minor ones and the doubt about old rows are done. The PST-189 doubt is unchanged, which is acceptable because it is the same as EXECUTE IMMEDIATE.

**Your question: is a program that is right by the manual refused now?** I found none. These still run:
- PREPARE after CLOSE; PREPARE then a good OPEN
- FETCH loop with a PREPARE of another statement inside
- a cursor after OPEN -2117 or PREPARE/OPEN -2122
- DDL prepared each time and executed once

I found no difference between Rust and Java. The nine lines of "Programs this changes" agree in en, zh and ja. USQ122 is registered and tested at refuse, measured and unguaranteed (PST-187, PST-201, rules test).

**Must fix**
1. `WHERE CURRENT OF` still uses the row of a stale cursor. `sql.rs:3487` `prepared_again` and the stale setting at `sql.rs:2875` do not clear `current_rows`; `sql/to_database.rs:723-731` looks only at `ended_by`.
   - Input: S1 = SELECT ... FOR UPDATE, OPEN C1, FETCH, PREPARE S1 with another text, `UPDATE ... WHERE CURRENT OF C1`. It changes the row of the old query without a word, while FETCH at the same place is refused. The same happens after a second OPEN that ends with -1003 before it reaches the database.
   - Refuse it as FETCH is, in Rust and Java (`CobolSql.java:7067`, `6399`, `8795`), with a row for each. Found by reading, not run.
2. "Programs this changes" (`databases.md` en 423-426, zh/ja 225-227) lacks three effects. Lines 411-412 state the first two as rules, but not as programs that change:
   - EXECUTE or OPEN of prepared DDL at another connection: ran there, now stops (PST-202, 203)
   - FETCH after a second OPEN that ended with an error, static cursors too: now stops (PST-207 shows only the prepared case)
   - PREPARE at another connection of the statement of an open cursor: 0 before, now -2122 (PST-191; missed before)
3. FETCH after a failed OPEN has two rules. `sql.md:839` says a FETCH of a cursor whose OPEN failed is USQ077 (`unguaranteed` gives ORA-01001). `sql.rs:3197` refuses it at every level, without a point, if the cursor was open before. Make it USQ077 too, or say in `sql.md:839` and at USQ077 why it differs.
4. The message for a static cursor is wrong. `sql.rs:3197` and `CobolSql.java:6781` tell it to open again "where its statement is prepared again (C-6)", but it has no prepared statement. Give the failed OPEN its own wording. `fetch_after_the_statement_is_prepared_again_c_6` in `cases.rs` pins the present text.
5. PST-210 (MODE=ANSI, COMMIT, then EXECUTE of the prepared TRUNCATE) is `ok` with 0, but its own page 9-10 says the statement needs no new PREPARE after COMMIT only "if you have not specified MODE=ANSI". DBMS_SQL Example 2 is not about Pro*COBOL. Give the reason why 9-10 does not decide, or make it `unsettled` or a point. PST-211 is fine: one PREPARE, one EXECUTE.

**Minor**
- PREPARE again of the *same* text also makes FETCH refused; C-6 speaks only of "if the SQL statement changes". The refusal is defensible, but `databases.md:412` should say it covers the same text.
- The web searches for USQ122, SQL-02122 and FETCH after PREPARE were "without a browser" (Bing and DuckDuckGo gave nothing to read). evidence.md asks for a real browser before a refusal: repeat it, or say why not.

**Not verified**
- All expected results of PST-200 to 216, `PST033.quiet`, and the warnings of PST-181, 187, 190 and 204 are expectations until they run against Oracle.
- Before the merge: `cargo check --tests`, `procobol_statements`, the `sql` tests of cobaltite-interp, `unspecified_sql`, the whole `oracle` suite, `cobaltite-description --features oracle`, `oracle-pdb-test.sh merge`, `manual_pages`, precheck.
- 8e8f41761 is red by the author's log (PST-200 had no program): it must not be batched without this correction.

**For cases.md**
- A state that makes one statement refused (stale cursor): go through every other statement that reads the same state (FETCH, CLOSE, CURRENT OF, DESCRIBE).
- A new refusal: each changed old result gets its line in "Programs this changes", not only a rule in the text.
- A refusal shared by two causes: read its message once for each cause.
