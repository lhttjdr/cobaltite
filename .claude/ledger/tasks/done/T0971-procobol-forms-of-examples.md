---
id: T0971
title: Pro*COBOL - forms which the guide shows and we refuse: PREPARE FROM without colon or quotes, GRANT ON DIRECTORY, DESCRIBE BIND lengths
short: Pro*COBOL 示例写法被拒绝
state: merged
priority: high
size: S
estimate_h: 4
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms
branch: t0971-oracle-sample-forms
depends: [T0954]
claims: [PREPARE, DESCRIBE, GRANT in the SQL crates]
progress: 100
commits: [9e17b6ef0]
batch: 296
---

## Brief

NEW-PREPARE-BARE (10.2, 9-14), NEW-PREPARE-UNQUOTED (10.2, E-55), NEW-DESCRIBE-REST (10.2, 11-11, Figure 11-5: type and name length 0 for all SQLDNUM elements), NEW-GRANT-DIRECTORY (10.2, ch. 13); SQLWARN after PREPARE of an UPDATE without WHERE (10.2, 9-5, USQ115). NEW-USING-MIXED (9-11, tables and single items mixed in USING): the text allows two readings, so it becomes a registered point, refused by default, one record with unguaranteed. Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases (before the code; Pro*COBOL 10.2 unless told)

| No | Input | Expected | Page |
|---|---|---|---|
| 1 | PREPARE S FROM MY-STMT, PIC X and VARCHAR, cursor | as FROM :MY-STMT | 9-14 |
| 2 | the same with COMMON_PARSER=YES | refused | 11.2, 14-33 |
| 3 | the same for Db2 and OpenESQL | refused: a host variable without colon is of Pro*COBOL | - |
| 4 | PREPARE S FROM SELECT ... LIKE 'SMIT%', over two lines | as in quotes | E-55, 8.1.5 |
| 5 | PREPARE S FROM INSERT ... VALUES (:A, :B), EXECUTE USING | :A, :B are placeholders, no host variables | E-55 |
| 6 | PREPARE S FROM DECLARE ... BEGIN ... END; | the block, with its semicolons | E-55, readme 644711 |
| 7 | unquoted, not Pro*COBOL | refused | - |
| 8 | GRANT READ ON DIRECTORY "Mydir" TO scott; REVOKE | sent as written; no table in the data flow; a table named DIRECTORY stays one | ch. 13 |
| 9 | DESCRIBE BIND VARIABLES, SQLDNUM 3, one found | types 0 0 0, name lengths 5 0 0, indicator name lengths 0 0 0 | 11-11, Fig. 11-5 (11-23) |
| 10 | DESCRIBE BIND VARIABLES, more found than SQLDNUM | as before | 11-8 |
| 11 | EXECUTE S USING :TABLE, :ITEM | point USQ134: refused; unguaranteed: one record, the first element | 9-11 |
| 12 | 11 with FOR 2 | unguaranteed: 2 rows are more than 1, error | 9-11, 7-12 |
| 13 | 11 for a block without ARRAYLEN ... EXECUTE | USQ134; unguaranteed: executed once | 9-11, 6-13 |
| 14 | 11 with ARRAYLEN ... EXECUTE | as before, whole tables | 6-13 |
| 15 | EXECUTE IMMEDIATE without quotes | DELETE, INSERT, UPDATE, or a block (DECLARE, BEGIN); not for another precompiler as a block | E-32 |

Places: prepareStatement and privileges of SQL.kg; dynamic, hosts and sql_rows of ir/src/sql.rs (sql_rows: `most` 1 as for OPEN); oracle_describe of description/src/sql.rs and oracleDescribe of CobolSql.java.

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 12:34 → 14:52 docs-writer: the joined tree (tests, corrections, commit). Logs: ~/.cobaltite/scratch-moved/sqltree (t3 to t8, pre).
- Found there and corrected: a VARCHAR2 host variable sent as NULL to a block which only reads it, or to a parameter IN, was filled with blanks (new with T0912): PHV-266, tests/oracle/hostnull-in. Left: an element of a host table which goes as NULL to a parameter IN of a call is still filled with blanks in run, as the mode is not asked for tables.
- 2026-12-29 The mixed USING is USQ134 (130, 131 OpenESQL, 132 T0912, 133 T1091). Its evidence record is not written yet; a web search in 4 queries (Yahoo! JAPAN, Bing, Google, DuckDuckGo captcha) listed no page that answers it by title; none was opened. PST numbers from PST-362.

- 2026-12-29 11:36 Code, tests, docs (en, zh, ja), design, inventory and evidence written, on f954b0efc and the follow-up of T1091: patch /home/demo/.cobaltite/patches/batch295/t0971/t0971-on-followup.patch, staged and not committed in /home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms. Evidence of USQ134 complete: E-30 has "must be either all scalars or all arrays" beside 9-11.
- 2026-12-29 11:45 Review 1 corrected, NOT compiled: 1 the block without quotes (SQL.kg, ir/src/sql.rs, execute_immediate_of_pro_cobol in interp and semantics, PST-370, guide in three languages); 2 expected text ends in END, said in design; 3 message, sql.toml, Unspecified.java, inventory, guide and unspecified-behaviour rest on E-30, the evidence has both readings of 9-11 and says that no real browser was connected (WebSearch is not among the tools of this agent, so it was not used); 4 the block runs once with the first element (execute_using_tables_and_items_usq134_9_11_e_30). Patch: /home/demo/.cobaltite/patches/batch295/t0971/t0971-on-followup-2.patch (whole, replaces t0971-on-followup.patch). precheck text and javac: nothing found. Same test commands, with PST-362 to PST-370.
- `cargo check --workspace --tests`: 0 errors, 0 warnings (before the last corrections). interp `sql`: 382 of 386; of the 4, two are those of T1091's follow-up, two were wrong expectations of new tests (corrected, NOT rerun). Changed after that run and not compiled: the message "X is not an item" for a missing item without a colon (ir/src/sql.rs, hosts), the internal error of USQ134, assertions of prepare_without_colon_or_quotes_9_14_e_55. Results of java, semantics and parser were lost with the machine.
- By case: 1 to 7 prepare_without_colon_or_quotes_9_14_e_55, PST-362 to PST-365, graph.rs prepare_without_quotes_and_grant_on_directory_e_55; 8 grant_on_directory_ch_13, PST-366; 9, 10 describe_bind_variables_sets_the_rest_11_11_11_23, PST-367; 11, 12 execute_using_tables_and_items_usq134_9_11_e_30, PST-368, PST-369; 13, 14 arraylen test at EXECUTE ... USING; 15 execute_immediate_of_pro_cobol (as before). Of 13 the run itself (executed once) has no test, only that it is accepted.
- 2026-12-29 14:59 docs-writer: an element of a host table sent as NULL to a parameter IN: the mode is asked for tables, with cursor variables and at a static block and CALL too (PHV-267, tests/oracle/hostnull-in-tab). Patch on 9e17b6ef0, not compiled in Rust and not run: `~/.cobaltite/patches/batch296/sql-tree/null-in-host-tables.patch`. It has the missing rows "Programs this changes" of T0911 as well.
- 2026-12-29 16:02 docs-writer: main 71a5ff7b3 merged into the SQL tree with the patch above, not committed and not compiled in Rust (worktree koopa-rs-t0971-check): `~/.cobaltite/patches/batch296/sql-tree/sql-tree-merged-on-71a5ff7b3.patch`. Commands for 12-30: `~/.cobaltite/scratch-moved/sqltree/tests-on-main.txt`.
- 2026-12-29 19:28 Batch 296, Oracle failures: patch ~/.cobaltite/patches/batch296/sql-tree/oracle-failures-on-join296-41.patch (applies to 44 too). The five tests are green on i-08a30b14b024c59bf; PLS-00306 for a table of VARCHAR2 given to TABLE OF CHAR was never measured, the database says PLS-00418.
- 2026-12-29 19:31 Old/new rows of the guide (sqlca.md, three languages): ~/.cobaltite/patches/batch296/sql-tree/guide-old-new-on-join296-45.patch; not run yet. ORA-24390 not told: USQ121 is not on main 71a5ff7b3.

## Commands of the run

```
R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; W=/home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms
$R <machine> $W 'cargo check --locked --workspace --tests'
$R <machine> $W 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-parser -p cobaltite-semantics -p cobaltite-description -p cobaltite-ir -p cobaltite-interp -p cobaltite-java'
$R <machine> $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test procobol_statements --test input'
$R <machine> $W 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'      # SQL.kg changed
$R <machine> $W 'COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle COBALTITE_STATEMENTS=PST34 tools/oracle-test.sh statements_of_pro_cobol'      # then PST35 and PST36, one after the other
$R <machine> $W tools/dev/precheck.sh      # after the commit
```

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:17 → 11:36 docs-writer (in T1039)
- 2026-12-29 11:07 → 11:17 docs-writer (shared with the join of T1039 and T1091)

## Result
2026-12-29 12:24 On the joined SQL tree (koopa-rs-join-sql5-295, tree b9e9ec7e6, left as it is) with T0970, T0971, T0972: worktree ../koopa-rs-t0971-check at f954b0efc, all staged (tree 2434aee16), nothing compiled with cargo. Patches in ~/.cobaltite/patches/batch295/join-sql5-t0970-t0971/: 1-t0971-on-join-sql5.patch, 2-t0970-t0972-on-1.patch, or all-on-f954b0efc.patch for the whole tree. They replace the single patches of the task. 99 points, no USQ132; sql.toml, Unspecified.java, inventory and the tables in en, zh, ja agree; the tests of both sides are all there; javac and precheck text clean.

2026-12-29 12:06 USQ132: this tree still has it, from its committed base (610d76537 of T0912); the diff of T0971 adds nothing of it. Without it, on f954b0efc in this order, all in ~/.cobaltite/patches/batch295/: t0971/t0912-floating-on-f954b0efc.patch (T0912's withdrawal, the conflicts with USQ129 and USQ133 resolved), t0971/t1091-followup-after-floating.patch, t0971/t0971-after-floating.patch. The three applied: worktree ../koopa-rs-t0971-check, 97 points, registry, lists of the test, Java and docs (en, zh, ja) agree; javac clean; not compiled with cargo.
2026-12-29 12:22 The web search for USQ134 and USQ128 as evidence: t0971/evidence-web-after-t0971.patch, after those three. USQ132 is withdrawn, so its line of the search is not needed. Without the three (tree with USQ132) it does not apply.


## Notes for others

### Web search for USQ134, USQ128 and USQ132 (manual-researcher, 2026-12-29)

Searched with WebSearch/WebFetch, no browser. All three are silent. USQ128 and USQ132 are not of this task, but docs/evidence/sql.md of this worktree says of both "The web was not searched".
- **USQ134** (tables beside single items in EXECUTE USING), in English, Japanese and Chinese. Pro\*C/C++ Precompiler Programmer's Guide 9.2, chapter 8 (https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_08arr.htm): "Mixing scalar host variables with host arrays in the VALUES, SET, INTO, or WHERE clause is not allowed. If any of the host variables is an array, all must be arrays." EXECUTE is only in its list of statements which take FOR; nothing on USING, nor on what a mix does. The other results are chapters of the Pro\*COBOL and Pro\*C guides, not opened. No post of Oracle staff.
- **USQ128** (DECIMAL of an SQLDA: rounded or cut), in English only, two queries: the chapters 4 and 11 of the Pro\*COBOL guides. Read: chapter 4 of 26 (https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/datatypes-and-host-variables.html): DECIMAL "is truncated to the declared length" if significant digits are lost, which the record has already. "On output, if the column has a fractional part, the digits after the decimal point are truncated" stands there under INTEGER, not DECIMAL.
- **USQ132** (which binary number a COMP-1 or COMP-2 gets), in English only, one query: the same chapter, "fractions do not convert exactly", which the record has already; pages of IBM and Micro Focus on other subjects.

## Review 1 (RETURN)

**T1091 follow-up (followup-on-f954b0efc.patch): PASS. T0971 (t0971-on-followup.patch): RETURN, small.** By reading only. I found no compile error in either patch. The one thing I ran was main's older binary, for point 1.

Follow-up of T1091: PASS
- The two changed tests no longer EXECUTE a query, so they reach their own message again and not USQ133. The unused closure `ok` is gone.
- PST-360 and PST-361 exist on f954b0efc and are added in en, zh and ja.

T0971: RETURN
1. **A valid form is still refused, and the guide now says it is not valid.**
   - Program: `EXEC SQL EXECUTE IMMEDIATE BEGIN DELETE FROM T; END; END-EXEC`.
   - E-32 (10.2) describes the text as "a text literal containing the SQL statement **or PL/SQL block** to be executed. The quotes may be omitted." The limit to DELETE, INSERT and UPDATE is for the SQL statement, not for the block.
   - `SQL.kg:2355` takes only those three, and the patch does not change that. Main's binary answers "not supported: EXECUTE IMMEDIATE BEGIN DELETE FROM T; END".
   - Case 15 of the task read the page too narrowly. `docs/using/input/databases.md:450` and its zh and ja copies state "an INSERT, UPDATE or DELETE only (E-32)".
   - Needed: take `DECLARE` and `BEGIN` there as in PREPARE, with a test and a PST row, and correct the sentence in three languages. The comment at `SQL.kg:2348` also needs it.

2. **One new assertion will probably fail** (`prepare_without_colon_or_quotes_9_14_e_55`, sql/cases.rs).
   - It expects the text of the unquoted block to end in `END;`.
   - The last `;` before END-EXEC is not part of the SQL statement: `execSQLStatement` ends it `%before { END-EXEC }`, and the COBOL grammar skips `;`. Main's `parse` of the program in point 1 shows that `;` outside `sqlStatement`. So the text should be `… END`.
   - At a database this does no harm: `bound_text` (`database.rs:1368`) and `CobolDatabase.java:729` add the `;` to a block.
   - Run the test first. If it fails, expect `END` there and say in the design page that the last `;` is added for the database. Do not change the grammar for it.

3. **USQ134: the point is right, but its text gives only one reading of 9-11.**
   - Really unsettled: yes. E-30 forbids the mix, and no page I read names the element. 7-10 names "the first element", but for static INSERT, UPDATE and DELETE only. Refused by default and `first-elements` with `unguaranteed` is right.
   - "If one … is an array, all must be arrays. Otherwise, only one record is then processed" can also mean: if none is an array, one record is processed. Then 9-11 says nothing about the mix. The task's brief names both readings.
   - The message, `sql.toml`, evidence, guide and unspecified-behaviour (three languages) state the first reading as a fact ("and with others 'only one record is then processed'"). Name both in the evidence. In the message, let E-30 carry the refusal.
   - The evidence says "The web, without a browser". The evidence rule asks for a real browser before a point is registered. The same gap is in T0990, so one decision by the PM can cover both.

4. **Case 13 has no test of the run.** A block with tables beside single items and `unguaranteed` is only lowered (`Ok(())`), as the author says. Add the run: executed once, with the first element.

**Your questions**
- **Rust and Java:** equal by reading.
  - DESCRIBE BIND VARIABLES sets the same three fields from the first unused element up to SQLDNUM in both. Nothing is touched where more variables are found than SQLDNUM.
  - PREPARE, GRANT and USQ134 are decided in the grammar and the IR, which all ways share. PST-362 to 369 are listed for run, compiled and Java, but have not run.
- **Pages:** 9-14 (`PREPARE S FROM MY-STMT`), E-55, Figure 11-5 (types 0 0 0, name lengths 5 0 0, indicator lengths 0 0 0) and the GRANT in ch. 13 all say what the tests expect.
- **Other valid forms:** `CREATE OR REPLACE DIRECTORY` and `DROP DIRECTORY` (ch. 13) are not refused for their form by main's binary. Items named `SELECT-TEXT`, `UPDATE-1` or `DELETE-T` stay host variables, with a test. I found no other form of the guide that is refused.

**To run:** the commands in the task file. `sql` of interp comes first, because the message "X is not an item", the internal error of USQ134 and the corrected assertions were never compiled. Then golden full (`SQL.kg` changed) and PST-362 to 369 at Oracle.

**Proposed line for `cases.md`:** "A parameter table that allows two things ('statement or PL/SQL block') and limits only one of them: test both."

## Review 2 (PASS)

**T0970: RETURN (two small points). T0972: PASS. T0971: PASS, all four points are answered.**
By reading only; none of the three was compiled or run. I ran main's older binary on small programs to see what is refused today.

T0970: RETURN

1. **TIMESTAMP with DB2 ECM is refused, and the reason given is false.**
   - Program: `--dialect MF --sql db2`, `01 TS SQL TYPE IS TIMESTAMP.`, `EXEC SQL SELECT A INTO :TS FROM T END-EXEC`.
   - Page: ymh1742952528027 says "OpenESQL **and DB2 ECM** only". goy1742952541121 lists `timestamp2 SQL TYPE IS TIMESTAMP` under "OpenESQL and DB2 ECM", beside `PIC X(29)`.
   - Place: `value` in `expanded`, `crates/cobaltite-ir/src/sql.rs` (~2912). It refuses every type of `sql_form_kind` when `open_esql` is none, with "that is a type of OpenESQL".
   - `docs/using/input/openesql.md` (section "SQL types of text, dates and times") and its zh and ja copies (line 121) say that all of them are "OpenESQL only". The design page itself quotes the page correctly.
   - The test `sql_types_of_open_esql_without_it_…` and OST-006 fix this refusal for TIMESTAMP, but only with no precompiler given.
   - Needed: with DB2, TIMESTAMP is a plain `PIC X(29)` host variable. Add a test and a row, and correct the sentence in three languages. Nothing is lost against today: main refuses it too ("the length of R is not known").

2. **TIME-RECORD from a `TIME` column of SQL Server is refused with a false reason.**
   - Program: `kind = "sqlserver"`, column `T TIME` (default scale 7), `SELECT T INTO :RT`, `RT SQL TYPE IS TIME-RECORD`.
   - `ColumnKind::of_sql_type` (`sql/odbc.rs` ~983) has no -154 (SQL_SS_TIME2), so the column is `Text`, and the driver gives `13:05:09.0000000`.
   - `records::received` returns `None` for any `.` in a time. The message is then "no page says what a record gets for a value which is not of its type", though it is a time.
   - The Java copy (`recordReceived`) has the same rule. It is not reached there yet, as Java has no ODBC.
   - Needed: take a fraction of zeros in both. Keep refusing one which is not 0, but with a message that names the fraction. A unit test in `records.rs` is enough.
   - The path in our code is read; the driver's text is from my knowledge of ODBC, not measured.

**Your questions**
- **Layouts:** all 11 types equal their pages (picture, sign, COMP-5, order, level 03). Level 49 under a deeper item is ours, and the comments say so for the types that had it before.
- **Dialect:** the short form `SQL DATE` is `%only(MF)`. Pro*COBOL and Db2 for z/OS programs keep the gap, with a test. A typedef called SQL stays one, with a test.
- **Versions:** there is no gate by release. The -OFFSET types are taken for older MF versions too (note only).
- **Run, compiled, Java:** Rust and Java are equal line by line. The compiled way is tested for DATE, TIMESTAMP-RECORD and DATE-RECORD only; the other rows honestly say `read`.
- **USQ135:** right as a point. It is tested at its place at the default and at `unguaranteed`, and in the registry at `measured`.
- **USQ136:** right without a value. It is tested at the default and at `unguaranteed`.
- **OST-025:** does not hold it up. The refusals sit in `set_record`, which the answers reach with a test. But PostgreSQL can test the fraction with one more SELECT in `sql_types_through_odbc_…`, before its UPDATE sets the fraction to 0. I would add it now. The offset through ODBC then stays `no-test`.
- **"Affected: none":** right. The older binary refuses such declarations, and also `include sqlca` with an own `SQLCA.cpy`.

**Notes**
- The evidence for USQ135 and USQ136 says that the web was not searched at all. The rule asks for that before a point is registered, so this is the same PM decision as for USQ134.
- No case has a record or CHAR-VARYING with OCCURS (a host table). By reading, `occurrence` keeps the form.

T0972: PASS
- `FOR READ ONLY` and `FOR UPDATE [OF …]` after a prepared statement follow vrs1742952484075. They are refused with another precompiler, with a test. The older binary already refuses that form in every dialect, so nothing is lost.
- A conflict between DECLARE and the prepared text is refused at OPEN through ODBC, with a test. With the answers of a description it is not noticed (note only).
- `INCLUDE sqlca` in either case applies to our own folders only, and an own `sqlca.cpy` comes first.

T0971: PASS (only the four points)
1. **`EXECUTE IMMEDIATE BEGIN …` / `DECLARE …`:** taken for Pro*COBOL and refused for the others. It has interp and dataflow tests and PST-370, and the guide is corrected in three languages. An item named `BEGIN-T` stays a host variable, with a test.
2. **The last `;`:** the expected text ends in `END`, and the design page says that the `;` is added for the database.
3. **USQ134:** the message, guide and unspecified-behaviour rest on E-30. The evidence and `sql.toml` name both readings of 9-11. The evidence says that no real browser was connected, which stays your decision.
4. **Block with a table beside a single item:** now run at `unguaranteed`, once, with `AA` and `5`.

To run and to merge
- **T0970/T0972:** parser `openesql`, semantics `model`, cobol `built_in_copybooks`, rules `unspecified_sql`, interp `sql`, Java `sql`, `compile.rs`, the ODBC tests with PostgreSQL, then golden full (`Cobol.kg` and `SQL.kg` changed).
- **T0971:** interp `sql`, semantics `dataflow`, PST-362 to PST-370 at Oracle, then golden full.
- **Merging both:** `unspecified_sql.rs` conflicts. The number of points is 89 in one and 98 in the other, and the lists of codes differ. Count them again after the merge.

**Proposed line for `cases.md`:** "A family of types or options with one 'only for X' note: read the note of each member. One may name a second product (TIMESTAMP: OpenESQL and DB2 ECM)."
