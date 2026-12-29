---
id: T0971
title: Pro*COBOL - forms which the guide shows and we refuse: PREPARE FROM without colon or quotes, GRANT ON DIRECTORY, DESCRIBE BIND lengths
short: Pro*COBOL 示例写法被拒绝
state: running
priority: high
size: S
estimate_h: 4
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms
branch: t0971-oracle-sample-forms
depends: [T0954]
claims: [PREPARE, DESCRIBE, GRANT in the SQL crates]
progress: 80
batch: 295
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
- 2026-12-29 The mixed USING is USQ134 (130, 131 OpenESQL, 132 T0912, 133 T1091). Its evidence record is not written yet; a web search in 4 queries (Yahoo! JAPAN, Bing, Google, DuckDuckGo captcha) listed no page that answers it by title; none was opened. PST numbers from PST-362.

- 2026-12-29 11:36 Code, tests, docs (en, zh, ja), design, inventory and evidence written, on f954b0efc and the follow-up of T1091: patch /home/demo/.cobaltite/patches/batch295/t0971/t0971-on-followup.patch, staged and not committed in /home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms. Evidence of USQ134 complete: E-30 has "must be either all scalars or all arrays" beside 9-11.
- 2026-12-29 11:45 Review 1 corrected, NOT compiled: 1 the block without quotes (SQL.kg, ir/src/sql.rs, execute_immediate_of_pro_cobol in interp and semantics, PST-370, guide in three languages); 2 expected text ends in END, said in design; 3 message, sql.toml, Unspecified.java, inventory, guide and unspecified-behaviour rest on E-30, the evidence has both readings of 9-11 and says that no real browser was connected (WebSearch is not among the tools of this agent, so it was not used); 4 the block runs once with the first element (execute_using_tables_and_items_usq134_9_11_e_30). Patch: /home/demo/.cobaltite/patches/batch295/t0971/t0971-on-followup-2.patch (whole, replaces t0971-on-followup.patch). precheck text and javac: nothing found. Same test commands, with PST-362 to PST-370.
- `cargo check --workspace --tests`: 0 errors, 0 warnings (before the last corrections). interp `sql`: 382 of 386; of the 4, two are those of T1091's follow-up, two were wrong expectations of new tests (corrected, NOT rerun). Changed after that run and not compiled: the message "X is not an item" for a missing item without a colon (ir/src/sql.rs, hosts), the internal error of USQ134, assertions of prepare_without_colon_or_quotes_9_14_e_55. Results of java, semantics and parser were lost with the machine.
- By case: 1 to 7 prepare_without_colon_or_quotes_9_14_e_55, PST-362 to PST-365, graph.rs prepare_without_quotes_and_grant_on_directory_e_55; 8 grant_on_directory_ch_13, PST-366; 9, 10 describe_bind_variables_sets_the_rest_11_11_11_23, PST-367; 11, 12 execute_using_tables_and_items_usq134_9_11_e_30, PST-368, PST-369; 13, 14 arraylen test at EXECUTE ... USING; 15 execute_immediate_of_pro_cobol (as before). Of 13 the run itself (executed once) has no test, only that it is accepted.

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

## Time
- 2026-12-29 11:17 → 11:36 docs-writer (in T1039)
- 2026-12-29 11:07 → 11:17 docs-writer (shared with the join of T1039 and T1091)

## Result

## Notes for others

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
