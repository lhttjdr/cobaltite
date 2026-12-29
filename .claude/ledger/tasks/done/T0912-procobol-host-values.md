---
id: T0912
title: Pro*COBOL - values in host variables: NULL, floating point, STRING, JUSTIFIED, conversions
short: Pro*COBOL 变量取值与转换
batch: 296
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0912-procobol-values
branch: t0912-procobol-values
depends: [T0870, T0911]
claims: [crates/cobaltite-description, crates/cobaltite-java/src/CobolDatabase.java, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/src/CobolDescription.java, crates/cobaltite-rules, crates/cobaltite-runtime/src/floating.rs, crates/cobaltite-interp/tests/sql, apps/cobaltite-cli/tests/oracle, apps/cobaltite-cli/tests/oracle-refused, apps/cobaltite-cli/tests/oracle-defects, apps/cobaltite-cli/tests/oracle.rs, design, docs]
size: M
estimate_h: 6
progress: 100
actual_min: 249
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S5, S6, S7, S8, R4, R6, R7, R9. What Oracle writes at the address of an item does not follow the rules of MOVE: also RETURNING, OUT binds of blocks and CALL, and OpenESQL through ODBC.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
Pages: Programmer's Guide 10.2 unless named. "M" = measured at Oracle Database Free through OCI (oci-4.txt); "to measure" = before the row is `ok`. All rows: run, compiled, Java, and answers where the database is not needed.
- C01 PHV186 PIC N of blanks sent: one blank; also in a host table, UPDATE ... SET; PIC N with text loses its trailing blanks; a VARCHAR of PIC N keeps what its length says | 4-30
- C02 PICX=VARCHAR2 PIC X, VAR IS VARCHAR2, VAR IS LONG, VAR IS CHAR with PICX=VARCHAR2, NULL with an indicator: blanks; element of a host table; RETURNING; OUT of a block | 4-8, 4-5 (LONG like VARCHAR2), 4-4
- C03 CHARF PIC X, VAR IS CHARF, VARCHAR, number, COMP-2: NULL leaves them | 4-4, 4-18; M
- C04 VAR IS STRING, NULL with an indicator | 4-7 "like VARCHAR2" and always ended by LOW-VALUE: to measure, else not known
- C05 NULL without an indicator, UNSAFE_NULL=YES: SQLCODE 0; the item is not known, also with PICX=VARCHAR2 (5-4 "undefined" against 4-8 blanks): refused where it is used (PHV146) | 5-4, 14-30
- C06 the same compiled: goes on where the item is not used, ends where it is used, in a MOVE, IF, DISPLAY, as a bind, in CALL USING; MOVE to it first makes it known; tables; an item of LINKAGE, EXTERNAL or of an outer program: refused at the statement | 5-4
- C07 SELECT INTO of more rows than the tables have, compiled: SQL-02112 where SQLERRD(3) is not used | 14-27
- C08 COMP-2 and COMP-1 sent: at most 15 digits of the binary value; compared with NUMBER, BINARY_FLOAT, BINARY_DOUBLE; in a host table, in a block, VAR IS FLOAT; negative, 0, 1E15, 1E-20 | 4-5; M; 1E200, 1E-200: to measure
- C09 fetched into COMP-2 and COMP-1: the nearest binary number; from NUMBER, BINARY_DOUBLE, BINARY_FLOAT, a text; RETURNING, OUT; MOVE and VALUE unchanged; COMP-1 of 1E100: to measure | 4-5; M
- C10 COMP-1 and COMP-2 in hexadecimal: as today, not measurable here: a row `unsettled` | -
- C11 VAR IS STRING fetched: X'00' after the text; the rest of the item: to measure; text of exactly n-1; longer: cut to n-1 with SQLWARN1; CHARZ keeps blanks and X'00' at the end | 4-4, 4-7, 4-36
- C12 JUSTIFIED PIC X and PIC N fetched: at the left; in a table, RETURNING, OUT; sent as its bytes are | 4-4, 4-24, 4-30 (inferred)
- C13 text into COMP, COMP-3, DISPLAY, COMP-1, COMP-2, a scaled item: '1234', '-1.5', ' 12 ', '+5', '1E3', '.5': its number | 4-31; blanks, sign, exponent: to measure
- C14 '10F', '', '1,5', '0x10' into a number: error, SQLCODE and SQLSTATE by release (1722 before 23, 3400 from 23), item unchanged; in row 2 of a host table the rows before are kept, SQLERRD(3) 1 | 4-31, 7-6; code to measure
- C15 '65543' into S9(4) COMP, '1000' into S9(3) COMP-3: as a NUMBER too large | 4-31
- C16 DATE, TIMESTAMP, INTERVAL, RAW, ROWID, LONG, CLOB into a number: error of Oracle, also where the text would be digits (NLS_DATE_FORMAT YYYYMMDD, RAW 1234) | Table 4-9; codes to measure
- C17 .5, -.5, 0, 12.50, 100 into PIC X and VARCHAR: no 0 before the point; 1/3 into 8: refused as today | 4-8; M
- C18 1.999 into DISPLAY forms: cut; also by VAR IS DISPLAY without a scale | measured only (oci-4.txt); 4-5 does not speak of DISPLAY. DONE: PHV-009, hostcut
- C19 a cut text in a host table without an indicator table, DBMS=V7/V8: cut, SQLWARN1, counted, the rows after it too (to measure); release 8.0: refused as today, 8.0.5 stops (10-6) | 7-4, 7-7; 8.0.5, 10-6
- C20 OpenESQL through ODBC: unchanged; floating point goes by its bytes already (to_odbc.rs); JUSTIFIED has no page | -
- C21 SQLWARN(5) of UPDATE/DELETE without WHERE (point of T0906): settled as USQ115, PHV098, with 8.0 SQLWARN4 | 5-8, 8-9, E-66; 8.0.5, 9-25

A NUMBER of 39 or 40 digits. "Oracle guarantees the portability of numbers with precision of up to 20 base-100 digits, which is equivalent to 39 or 40 decimal digits depending on the position of the decimal point" (SQL Language Reference 10.2, 2-10; the same in 19 and 23, ch. 2, NUMBER Data Type). 1/3 has 40 digits, 12/7 has 39, and so has nearly every AVG or division. Today run, compiled and Java refuse each of them: "is no NUMBER of Oracle (SQL Language Reference 23, 2-12)" (`oracle_number`, `oracleNumber`).
- C22 `SELECT 1 / 3`, `12 / 7`, `-1 / 3`, AVG of 1, 2 and 2 (1.66...67) INTO S9(4) COMP, S9(3)V9(4) COMP-3, S9(5)V99 DISPLAY: 0, 1, 0, 1 and .3333, 1.7142, -.3333, 1.6666, and .33, 1.71, -.33, 1.66: cut, never rounded; 2/3 into V99 is .66 | 4-5; DISPLAY measured only. PHV-217
- C23 the same by FETCH, into a host table, from a cursor variable, RETURNING, OUT and IN OUT of a block, CALL ... INTO, an ANSI descriptor and an SQLDA (DECIMAL, INTEGER): as C22 | 4-5, 10-12, 11-12; DISPLAY set by a block: to measure. PHV-222
- C24 into COMP-2 and COMP-1: the nearest binary number of all 40 digits, not of the first 38 | 4-5; 1/3: to measure (oci-4.txt has only .1). With C09; refused until then, PHV-223
- C25 a tie: 18014398509481986 + 1/POWER(10,22) (39 digits) into COMP-2 is 18014398509481988; the first 38 digits alone give ...984. With POWER(10,23) the 1 is lost, as 17 digits before the point take 9 of the 20 pairs | 4-5; to measure. With C09
- C26 into PIC X(45) and VARCHAR: '.' and 40 digits; 12/7 '1.' and 38 digits; -1/3, 1/30, 1E-20/3; into X(8) cut, with the indicator 41 | 4-8; measured is only the length 41 of 1/3 in 8 characters, the texts are to measure. Refused until then, PHV-223
- C27 1E30/3 into S9(18) COMP and COMP-3: ORA-01455, ORA-01457, items as for other numbers too large; 196630/3 into S9(4) COMP: -1455 and the low-order bytes, 7; 100000/3 likewise | 4-31, 8-24; oci-3.txt. PHV-219. 1E125/3 into COMP-2 and COMP-1: to measure, with C09
- C28 1E-20/3 (40 digits and an exponent) into S9(4) COMP and V9(4) COMP-3: 0 | 4-5. PHV-220. Into COMP-2: its nearest, with C09
- C29 `WHERE V = :D` with D fetched from 1/3 finds no row for COMP-3, as D has fewer digits | inferred from 4-5; to measure
- C30 what is a NUMBER is told by its 20 pairs from the point, not by its length: 40 digits with an odd count before the point, and 41 digits, are none and refused; the same for answers (`rows`, `sets`); answers for Db2 and OpenESQL stay at 38 | SQL Language Reference 10.2, 2-10. PHV-225, PHV-227
- C31 through ODBC (`to_odbc.rs`): a limit of its own, 38 digits, with a test | -. PHV-227
- C32 the PL/SQL interpreter: a host variable OUT which gets 2/3 or -12/7 there: the same as with the database | PL/SQL Language Reference 23, NUMBER Data Types. PHV-226
- C33 a cut number: indicator 0, SQLWARN blank | 5-3, 8-9. PHV-218
- C34 -1/3 into COMP-3 and DISPLAY with a sign and no decimals: 0; whether its bytes have the sign C or D: to measure. Into an item without a sign: 0; -12/7 there is refused as PHV-012 | 4-5. PHV-221, unsettled
- C35 VAR IS DECIMAL(5,2) and DISPLAY(5,2): 2/3 is .67, rounded | 4-35. PHV-224. VAR IS FLOAT and STRING: refused, PHV-223
- C36 V9(38) (Micro Focus), COMP-5 and VAR IS INTEGER, UNSIGNED: cut | 4-5. PHV-217
- C37 VAR IS NUMBER and VARNUM both ways: all 20 pairs; fetched, sent back, `WHERE V = :D` finds the row (`oracle_number_of` overflows i128 with 20 pairs: to correct with it) | 8.0.5, 4-13, 4-19. Refused until then, PHV-223
- C38 COMP-1: a tie of floats plus 1E-30 (rounded once or twice?), 1E125/3 | 4-5; to measure, with C09
Form decided: `Value::Long`, the number cut to 38 digits and the text of all; Java keeps the BigDecimal (design/procobol-host-variables.md, "Decisions").

Places in the code: put_row, set_host, set_external_host, give_as, host_text, without_decimals, number_as_characters, cut_refused of sql.rs; given.rs; column_define of sql/oracle.rs (DATE and RAW come as text); cobaltite_ir::undefined and native/src/undefined.rs for C06.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 04:10 → 2026-12-29 04:14 procobol-engineer
- 2026-12-29 08:16 (time counted in T0911)
- 2026-12-29 08:20 → 2026-12-29 08:55 procobol-engineer (08:21 to 08:33 were T0911)
- 2026-12-29 08:55 → 2026-12-29 09:20 procobol-engineer
- 2026-12-29 09:23 → 2026-12-29 10:52 procobol-engineer
- 2026-12-29 10:54 → 2026-12-29 11:09 procobol-engineer
- 2026-12-29 11:11 → 2026-12-29 11:34 procobol-engineer
- 2026-12-29 11:35 → 2026-12-29 11:54 procobol-engineer
- 2026-12-29 11:58 → 2026-12-29 12:15 procobol-engineer (5 min here, 12 min on T0913)
- 2026-12-29 12:21 → 2026-12-29 13:07 procobol-engineer (about 5 min of it the table of T0913)

## Log
- 2026-12-29 13:07 procobol-engineer: step 3 compiled and run for the first time, both points of its second review done; see Result. No commit, as told: after-review.patch
- 2026-12-29 12:15 procobol-engineer: m17.py run, the 4 points of the review of step 3 and the notes corrected, both patches rebuilt; waits for a machine
- 2026-12-29 04:14 Cases written, code read, no code yet. Stopped for the review points of T0911
- 2026-12-29 08:16 Cases C22 to C32 for a NUMBER of 39 or 40 digits, with the form proposed and three questions. No code. Stopped for the review of the case table
- 2026-12-29 08:55 Table corrected (C18 to C38), first step written: PHV-009, PHV-217 to PHV-227. Not built, not run, not committed: no machine. Patch ~/.cobaltite/patches/batch294/t0912/t0912-step1-on-t0911-review3.patch, on T0911's tree
- 2026-12-29 09:20 Points of the last review for step 1 done (all rows checked before anything is set, USQ128). m8 to m11 ran at Oracle (oci-8 to oci-11.txt): PHV-214, 221, 222 settled, a block rounds where a fetch cuts (PHV-232), new defect PHV-231. Step 1 joined on tree 1d1f51ee9: join-sql/11-t0912.patch, commands3.txt. No Rust compiled, no COBOL program run at a database
- 2026-12-29 09:52 Step 2 written in Rust and Java: DISPLAY rounded or cut by its type, ORA-24353, 24355, 1426, the sign of 0, NULL into VARCHAR2, STRING, JUSTIFIED, floating point, PIC N of blanks, USQ038 in the check pass. Measured first: oci-13, oci-14 (only the DISPLAY of type 91 had been measured before, and the other four are rounded)
- 2026-12-29 10:03 Pages en, zh, ja, design and probes of step 2 written; tests without a database green but for 7 of the join (the same 7 in Java). Patches in join-sql: 12-t0911-points-and-fixes (needed by 11, which does not compile alone), 13-t0912-step2, 14-t0912-step3a (PHV-016 .5 without a 0; PHV-149 a text cut in a host table from 8.1 on)
- 2026-12-29 10:52 Steps 1, 2 and 3a run at Oracle, by run, compiled and Java. What fails is of the join only (see Result). Logs: ~/.cobaltite/scratch-moved/t0912/log. User T0912P dropped, folders of the machine removed
- 2026-12-29 11:09 The four points of review-t0912.txt and the table of changed results written; 11 to 14 carried over to 251feb905 with them as one commit, 610d76537 on branch t0912-b295 (worktree ../koopa-rs-t0912-b295). NOT compiled with cargo and not run: only rustfmt parse, javac and the case table (249 rows, 0 faults). Also found: a COMP-1 near the middle of two of its numbers is in doubt too (oci-9.txt:67-68), in USQ132. To run: workspace check; rules; interp and java `sql`; cli `guide_sqlerrd`; oracle with_the_database, in_java_with_the_database, refused_with_the_database, a_cursor_for_update, a_scrollable_cursor, a_longer_value. Next: ~/.cobaltite/patches/batch295/t0912/next-step3-a.patch (UNSAFE_NULL, SQL-02112), its test in compile.rs, the zh and ja sentences, C13 to C16, ORA-01406 of 8.0.
- 2026-12-29 11:34 Review 4 written, NOT committed: the machine ended before the last run. Short decimals do differ from the nearest double (1.9, .35, .57, .7, 1.13; fetch, block and CALL agree), but the client's arithmetic is found and gives every measured number (oci-16.txt, 10194 of 10194 in Rust and in Java). So nothing is refused, USQ132 is withdrawn, and 39/40 digits go into IEEE COMP-1 and COMP-2 too. On main a fetched 1.9 moved to S9(5)V99 gives 1.89, now 1.90. Work tree koopa-rs-t0912-b295 (staged, on 610d76537), patch ~/.cobaltite/patches/batch295/t0912/t0912-floating-on-610d76537.patch
- 2026-12-29 11:34 EBCDIC note of review 4: EXEC SQL with CHARSET"EBCDIC" is refused before the run in Rust ("not supported: EXEC SQL with CHARSET") and in Java, so no program reaches these blanks. Nothing changed
- 2026-12-29 11:40 Joined SQL tree made without cargo (koopa-rs-join-sql5-295); review 5 passes T0912, its two corrections are in it and in step 3
- 2026-12-29 11:54 Step 3 written in Rust and Java with cases, programs, docs and the probe m17.py; not compiled with cargo. blocked: no machine

### To run: ONE run on the joined SQL tree, then step 3
M = the machine, P = /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh, W = /home/demo/Workspaces/koopa-rs-join-sql5-295: branch join-sql5-295 at f954b0efc, all else staged, nothing compiled. It has T1024, T1036, T1040, T0912, 1c0b92299, f954b0efc with the follow-up of T1091 (which removes the doubled `let ok`), 007c8e91f (T1088), 2da77fd2a (T1095), 1700184de and the correction of review 4 and 5. Whole patch: ~/.cobaltite/patches/batch295/join-sql5/B-all-on-f954b0efc.patch. It replaces the run of t0912-b295. T0971 after its review: its patch conflicts only in crates/cobaltite-rules/tests/unspecified_sql.rs. Stop after a step which fails.
1. `$P $M $W 'cargo check --locked --workspace --tests 2>&1 | tail -40'`: no warning
2. `$P $M $W 'cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-ir 2>&1 | grep -E "test result|FAILED|panicked|^error|overflow|signal"'`
3. `$P $M $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql 2>&1 | tail -60; cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified 2>&1 | tail -60'`
4. `$P $M $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_sqlerrd 2>&1 | tail -40'`, and the tests of graph which the commits touch
5. Green: commit, then `$P $M $W 'tools/dev/precheck.sh <base of the batch>'`
6. `$P $M $W 'COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh'` once, all of the suite (131 programs, 61 refused). Never run: hostfloat-digits (its SQLERRD(3) lines are my reading of 7-6)
7. `$P $M $W 'bash tools/odbc-test.sh'` once
8. While Oracle is up: design/probes/procobol-sqlca/m18.py of the step 3 tree (as m17.py: ocilib.py with a user of its own), output to oci-18.txt
9. Step 3, W = /home/demo/Workspaces/koopa-rs-t0912-step3 (at 610d76537, staged, never compiled; patch ~/.cobaltite/patches/batch295/t0912/step3-with-floating-on-610d76537.patch): put it on the joined commit with ~/.cobaltite/patches/batch295/t0912/step3-alone-after-floating.patch (`git apply --3way --index`; checked, no conflict), then steps 1 to 6 with `-p cobaltite-description --lib texts_into_numbers`, `-p cobaltite-java --test texts_into_numbers` and `-p cobaltite-cli --test compile null_with_unsafe_null` (136 programs, 65 refused)

### Step 3: corrected by its review, not compiled
Measured with m17.py on i-002808bf7ceabee5f at 12:00, the same at AL32UTF8 and JA16SJIS (design/probes/procobol-sqlca/oci-17.txt; copies in ~/.cobaltite/patches/batch295/t0912/m17). User T0912 dropped, folder removed.
- **ORA-00932 comes by the type, when the query is executed**: also for a NULL, without a row, and `SELECT 5, SYSDATE` leaves the first item. The inferred behaviour was wrong. Now `columns_of` (Java `columnsOf`) looks at the types before the first row is fetched.
- **Forms**: '5.', '1E+3', '1E-3', '1e3' and a tab around are numbers; '.', 'E3', '- 5', '1 2', '--5', X'00', Inf, NaN and every character which is not ASCII are ORA-03400. 1E126 and 41 digits go into a FLOAT by no rule known: refused.
- **Types**: NCHAR and NVARCHAR2 are as CHAR. TIMESTAMP with zones, INTERVAL, BLOB, NCLOB are ORA-00932, in Java too. UROWID has another name than ROWID in the text, and ODPI-C has one type for both: both refused. BINARY_FLOAT and BINARY_DOUBLE refused (1.5 only is measured).
- **Array**: rows 1, ORA-03400, as PHV-250 has it.
- Point 1: one rule in Rust and Java, 62 lines in texts-into-numbers.tsv, 15 of them bytes. Java gives all 62 (javac and java run here). Point 2: hostmanyrows.out. Point 3: PHV-250 to PHV-263. Point 4: sqlca.md, three languages, 4 rows. Notes: the error of `columns` is told; UROWID. The evidence has the web search.
- Open, for m18.py (written, never run): '5-', '1E', a line feed, numbers beyond a NUMBER, BINARY_FLOAT and BINARY_DOUBLE, BFILE, JSON, and a cursor defined after OPEN: that FETCH, not OPEN, has the -932 is from reading only.
- Left: ORA-01406 of release 8.0 for a text cut in a host table.

## Result

**After the second review (2026-12-29 13:07).** ~/.cobaltite/patches/batch295/t0912/after-review.patch, against the staged tree b9e9ec7e6 of koopa-rs-join-sql5-295, gives the tree 40f08b858. It holds step 3 AND the corrections: step 3 was in neither koopa-rs-join-sql5-295 nor koopa-rs-t0971-check. On t0971-check (as of 13:03) it has two conflicts, both "keep both sides": the literal of `Executing` in sql.rs (`dates` and `columns`), and two sections of docs/evidence/sql.md.
- m18.py (oci-18.txt, 434 lines, the same at both databases; also in patches/batch295/t0912/m18). Order of Pro*COBOL: OPEN is no error, each FETCH into a number is -932, also for a NULL and without a row, for a cursor and a cursor variable. The cursor stays at its row: a FETCH into a text gets it, at each number of rows ahead. So -932 is no longer USQ117 (PHV-264). After -3400 the row depends on the rows ahead: USQ117 stays, its text, `what`, guide and change table name it (PHV-265, fetch-after-no-number.cbl).
- Also measured, and the code follows: '5-', '1E', '1.2.3', X'0D' and bytes which are no character of the set are -3400, a line feed around is as a blank, BFILE is -932. Still refused: a text beyond a NUMBER, BINARY_FLOAT and BINARY_DOUBLE (numbers measured, no rule found), JSON.
- Changed result found by the run: samecharset-number (X'E38182FF' into a number) was refused and is SQLCODE -3400; it moved to tests/oracle. The CSTOP test used that refusal and has another one.
- hostmf.cbl did not compile on the joined tree: its literals 1.0E+100 are beyond Micro Focus's range (now 1.0E+30).
- Tests: description texts_into_numbers 72 lines; interp sql 383; java sql 417; compile null_with_unsafe_null 1; guide_sqlerrd 6; rules unspecified_sql, docs_contents, manual_pages, design_cases 51; java unspecified and texts_into_numbers 3; check without warnings. Oracle, filter with_the_database, whole tables: 133 of 137 programs right by run and compiled, 133 in Java, 63 of 67 refusals; the others (test programs, no code) corrected and run again alone, green; CSTOP green. Not run: the other Oracle suites and tests, ODBC, golden, NIST, precheck (nothing is committed).


Step 3 after its review (2026-12-29 12:15): see "Step 3: corrected by its review". Case table 263 rows, 0 faults.

Steps 1, 2 and 3a (PHV-016, PHV-149) are written in Rust and Java, with pages in three languages. The tree is /home/demo/Workspaces/koopa-rs-t0912-on-join, uncommitted, on the join of 1d1f51ee9. Patches in ~/.cobaltite/patches/batch294/join-sql, to be applied in this order: 11-t0912, 12-t0911-points-and-fixes, 13-t0912-step2, 14-t0912-step3a (this one also corrects what Oracle showed in step 2, and two defects of ODPI-C for T0911). Only the tree after 12, 13 or 14 compiles.

Run on the machine, uncommitted tree:
- `cargo check --workspace --tests`: no warning. interp `sql` 371 passed, java `sql` 404 passed, the same 7 fail in both: usq126, usq127, usq123, declared_in_another_program_of_the_source, host_tables_which_a_block_only_gives_values, rows_processed_by_call (usq119), static_text_with_the_codes_of_the_source. rules: only PCR-100 fails ("no edition VC 12.0)").
- Oracle, filter with_the_database: 122 of 130 programs right by run and compiled, 128 in Java. The other 8: the panic at sql/to_database.rs:847 (`of_using` with USING DESCRIPTOR: ansicharf, ansivarmf, descvals, method4, method4mf, samecharset-bnddv; run and compiled) and USQ123 refused for a descriptor (ansifor, method4for; Java too). None is of this task; the join has a correction of `of_using`. These 8 programs have to be run again with it.
- Oracle: cursor_for_update 3 of 3, a_longer_value_of_the_database, and the other 7 tests of the filter green.
- Not run: precheck.sh (nothing is committed), the other Oracle suites, golden and NIST.

Changed results: a DECIMAL of an SQLDA whose format has fewer decimals than the number stops with USQ128 (PHV-228); a block rounds COMP-3 and DISPLAY.
Measured and used by step 2 (oci-9, oci-10): a double is sent with 15 digits, half away from zero; a double fetched is not always the nearest; STRING has X'00' right after its text; texts into numbers have their codes.
Left, step 3: C05 to C07 (UNSAFE_NULL and SQL-02112 in compiled programs: PHV-048, 067, 146, 150), C13 to C16 (texts and dates into numbers: PHV-015, 142, 143; ORA-00932 needs the type of the column at `column_define` and in Java), and ORA-01406 of the release 8.0 for a host table.

- From T0906: UPDATE or DELETE without WHERE sets SQLWARN(5) by chapter 5 of the guide; the table of chapters 8 and 9 calls SQLWARN4 "no longer in use". Settle which field it is (count from 0 or 1), correct or register it, with a row.

## Notes for others

- 2026-12-29, web search for USQ132 done (WebSearch/WebFetch, no browser): silent, the point stays. Record: `docs/evidence/README.md#procobol-number-into-floating-point` on branch t0997-mf-research; replace "The web was not searched" of the USQ132 entry in sql.md by a link to it.
  - New page: OCI guide 9.2 and 19, OCINumberToReal, "only converts NUMBERs up to LDBL_DIG, DBL_DIG, or FLT_DIG digits of precision" (15 for a double). No page says that a fetch into FLOAT uses it.
  - Calculated from oci-9.txt: the doubles lie within 1.2 units of the number of the first 8 base-100 digits (12/7, 1E125/3, 18014398509481986 too), sometimes cut, sometimes rounded. So `unguaranteed: nearest` is known to be wrong for most of them; its warning should say so.

- USQ128 is taken (DECIMAL of an SQLDA). A client which fetched rows ahead still gives them after COMMIT for a FOR UPDATE cursor (oci-8.txt), against 3-16; nothing ahead is fetched here, so the page holds.

- 2026-12-29 pm: web search for USQ115 to USQ119, FOR 0, P in PICTURE, PST084/096: `~/.cobaltite/patches/batch292/web-search-procobol.md`. FOR 0 processes no rows (Precompilers 21, 9.7), P entry lacks PCB-00209; the rest stays as registered. What T0911 does not take is done here.
- 2026-12-29 researcher: which error a fetch of a text that is no number, or of a DATE, into a numeric host variable gives, by release. **Still not settled before 23: keep the refusal**, but three statements of the evidence can be made exact (docs/evidence/sql.md#procobol-text-into-number).
  - **ORA-03400 belongs to the new release.** Its page of Error Help (https://docs.oracle.com/en/error-help/db/ora-03400/) offers 26ai only, and none of our Error Messages books 8.0.5 to 21 has it. Text: "Conversion failed from column type ... to define type ... for column name ... at define position or name ..."; cause: "Attempted conversion from column type to define type failed on server side". So the server makes this error. That an older server with a new client gives another one follows from it, but is not written.
  - **There are two candidates before 23, not one.** ORA-01454 "cannot convert column into numeric datatype", cause "A non-numeric value could not be converted into a number value", stands beside ORA-01455, which a fetch does give: Error Messages 8.0.5 (PDF p. 366), 8.1.5 to 9.0, 9.2 (p. 171), 19 (p. 2193), 21 (p. 2347), with the message alone in 12.1, 12.2 and 18. The books 10.2 and 11.2 leave out both 01454 and 01455. ORA-01722 "invalid number" is in the same books, and its cause up to 9.2 speaks of "arithmetic functions or expressions". No page says which of the two a fetch gives. The refusal and the evidence should name both; today they name ORA-01722 alone.
  - **DATE:** ORA-00932 "inconsistent datatypes" is in the books of every release looked at (8.0.5, 9.2, 19, 21), with operations and database objects as causes, not a fetch. Error Help has a new text for it beside the old one. That a fetch of a DATE gives it before 23 is likely, and not written.
  - **Guides:** the sentence on 1234, 65543 and 10F is the same in Pro*COBOL 1.8 (supplement, ch. 1), 8.0.5 to 26, Pro*C 19 (5.2) and Precompilers 1.8 (ch. 3), which adds "It is your responsibility to make sure that values are convertible". OCI 7.3 (ch. 3): "you will get an error when you execute the statement", for an INSERT. None names a number.
  - **Searched without result:** all of reference/oracle (Error Messages, Pro*COBOL, Pro*C, Precompilers, OCI 7.3, 19 and 26, the sample programs); the web in English, Japanese and Chinese, searched with WebSearch/WebFetch, no browser: ORA-01722, 01454, 03400 and 00932 with fetch, define, OCIStmtFetch, Pro*C, Pro*COBOL, ODPI-C, python-oracledb, node-oracledb, DBD::Oracle. Oracle Support 2957120.1 and 2099286.1 came back empty (a search excerpt of one has ORA-01722 at OCIStmtFetch, without the statement), and a Chinese blog on OCI (csdn, haiross 49153317), whose excerpt says the conversion fails at the fetch, answered with an error. A hint for ORA-01722, no evidence.
  - What would settle it: a measurement on an Oracle Database Free of release 21 (Express Edition). That is a decision of the PM.

## Review 1 (RETURN)

T0912, case table before code, by reading (I calculated C25; nothing was run at Oracle). **RETURN: correct the table; the plan is sound.**

**Must fix**
1. C25 is wrong. A NUMBER has 20 base-100 digits, aligned at the point: 17 digits before it take 9, so 22 decimals are left. 1/POWER(10,23) is lost, and the tie gives ...984. Use POWER(10,22), 39 digits: ...988.
2. C30: 40 digits are not always a NUMBER; with an odd count before the point only 39 fit. Test the 20 pairs, not the length, also for answers. Add rows: 40 digits badly aligned; Db2 and OpenESQL answers stay at 38.
3. The form forgets VAR IS NUMBER and VARNUM, which need all digits (`oracle_number_bytes`). The way back, `oracle_number_of`, overflows i128 with 20 pairs. Rows: fetch 1/3 there, send it back, `WHERE V = :D` finds the row (unlike C29).
4. Sources. DISPLAY (C18, C22): 4-5 does not speak of cutting; it is measured only (oci-4.txt, 1.999). C24: oci-4.txt has .1 into COMP-2, not 1/3: to measure. C29 is inferred from 4-5. C26: only the length 41 is measured.
5. C31: `to_odbc.rs`:2632 calls the same `oracle_number`. ODBC needs its own limit of 38 and a test, or it changes unnoticed.

**Missing rows**
- SQLWARN and indicator: a cut number gives indicator 0 and no SQLWARN1 (5-5, 8-9); 1/3 cut in PIC X has indicator 41 at OCI.
- -1/3 into COMP-3 and DISPLAY without decimals: is the zero positive or negative (X'0C', X'0D')? Measure. -1/3 into an unsigned item: PHV-012 refuses numbers below 0; say if a cut to 0 is one.
- 100000/3 into S9(4) COMP: -1455 and the low-order bytes (PHV-011). COMP-1: a tie (rounded once or twice?) and 1E125/3.
- V9(38), COMP with V, COMP-5; VAR IS DECIMAL, DISPLAY, FLOAT, STRING; -1/3, 1/30 and 1E-20/3 into PIC X(45). Give AVG its values.

**Where two ways can differ**: Rust cuts to 38 digits, Java keeps BigDecimal. Compare V9(38), the text and COMP-2 in all three.

**Questions**
1. A value of its own (cut number and text with all digits). A second field can be ignored with `_`, which cuts without a word; a new variant is met by the compiler, but check each `_ =>` arm. Cutting to 38, not rounding, is right for COMP, COMP-3 and DISPLAY.
2. Keep C25, corrected; what the client of Oracle gives must be measured.
3. Yes for C22 and C23 as a first step, with C18 (DISPLAY is refused today) and C27, C28, C30 to C32. In that step COMP-1/2, PIC X, VARCHAR and NUMBER/VARNUM stay refused by a message of their own, each with a test. C24 comes with C09: the conversion to COMP-2 is one bit off today (S6), so C24 cannot be right before it.

### PM decision, 2026-12-29

The review is accepted. First step: C22, C23 with C18, C27, C28, C30 to C32; COMP-1/2, PIC X, VARCHAR and NUMBER/VARNUM stay refused there, each by a message of its own with a test. C24 comes with C09. What only Oracle can show gets a script now and runs when a machine is there.

## Review 2 (RETURN)

T0912 step 1 and T0911, by reading only: nothing compiled or run, m8.py and m9.py not run.
The T0912 patch changed while I read. This is about the one of 08:57:40 (174473 bytes), which **no longer has the cut you ask about**: a DECIMAL of an SQLDA is rounded again (1.99999 gives 2.0000, "no changed result", PHV-228 `unsettled`).

**T0912 step 1: RETURN (small)**
Answer (1): neither way is settled.
- For the cut: Programmer's Guide 10.2, 4-5, DECIMAL ("truncated to the declared length"), and oci-4.txt lines 27-35 (DECIMAL define with precision/scale 5,2: 1.999 gives 1.99).
- For rounding: 11-14 ("3.456 becomes 3.46"), which is about the scale of the described column. 11-7 (the format) is silent. That SQLLIB passes the format to OCI as these attributes is inferred. Keeping the old result is defensible.

Answer (2): the types are refused at their place, with the same texts in Rust and Java and a test for each, but **not before anything is changed**.
1. Must: `put_row` (crates/cobaltite-description/src/sql.rs:5295; Java CobolSql.java, about 10665) checks in advance only `if !self.oracle`. For Oracle, `SELECT 1, 1/3 INTO :A, :D2` (D2 COMP-2) sets A, then refuses. Host tables have their earlier rows set, `oracle_put_row` (sql.rs:5002) goes item by item, and RETURNING has already run its INSERT. Only `give_back` (blocks, CALL) checks all first. Do the same for rows and the SQLDA; for RETURNING say in the design that the statement has run. Each refusal test has one host variable: add one with two, and one with two rows.
2. Must: sqlca.md (en, zh, ja) and design/procobol-host-variables.md:52 state the SQLDA rounding as a fact of 11-14, while PHV-228 is `unsettled`. Say that 4-5 reads the other way and that SQLLIB is not measured. PHV-228 cites 11-7 and 11-14 but not 4-5. An OCI probe such as m9.py cannot settle it; only a page on SQLLIB can. PM: register it as an unspecified point?
3. Minor: a long number into PIC N passes `long_not_yet` and ends with "needs a text, not a number", as every number there does. No wrong data, but no row or test.
4. Minor: -12/7 into an unsigned item is refused as "-1", the cut number, not the one the database gave.
5. Read as right: 20 pairs, cut to 38 digits and then to the item, ODBC and other SQL stay at 38, ROUND/TO_CHAR remedies in all three languages.

**T0911: PASS by reading**, subject to compile, the Oracle run and m8.py (PHV-214 is `unsettled` until then).
Answer (3): yes, Rust and Java test the text sent at OPEN, after CURRENT OF has added FOR UPDATE. So a prepared FOR UPDATE query counts, and so does a CURRENT OF later in the source or in another of its programs. Cursor variables fetch nothing ahead.
6. A CURRENT OF that is only inside a prepared statement's text does not mark the cursor, unless its query says FOR UPDATE. No row names this.
7. Java, SCROLL with FOR UPDATE: executeQuery fetches the first row, so OPEN, COMMIT, FETCH may give a row where run gives ORA-01002. The design names the exception; I found no row, test or guide line.
8. No tests for: prepared FOR UPDATE, then COMMIT and FETCH; CURRENT OF only in another program of the source; a cursor variable FOR UPDATE over COMMIT.

For cases.md: "A refusal for one item of a row: also with an item before it, and in the second row of a host table."

## Review 3 (RETURN)

T0912, patches 12, 13 and 14, in the tree koopa-rs-t0912-on-join: **RETURN.** By reading only; I compiled and ran nothing. The tree is uncommitted. By its Result, 7 interp tests fail (the same 7 in Java), and 8 Oracle programs fail (2 of them also in Java) and are to be run again.

**Your question: is each changed result told with old and new? No, none is.** `docs/using/input/sqlca.md:87-150` tells the new value only. Programs that ran on main and now give another result, without a word:
- COMP-1 sent: .1 goes as .100000001490116, was 0.1. So `WHERE V = :C1` on a NUMBER .1 found the row and now finds none. The guide has the value but not this effect. COMP-2 sent: at most 15 digits, was up to 16 (0.09999999999999999, now 0.1).
- NULL into PICX=VARCHAR2, `VAR IS VARCHAR2` or an SQLDA type 1 buffer: blanks, was the old text.
- STRING and CHARZ fetched: X'00' right behind the text, was blanks with X'00' at the end.
- JUSTIFIED: text at the left, was at the right.
- `VAR IS CHAR` with PICX=VARCHAR2: sent without trailing blanks. PIC N of blanks: sent as one blank, was empty.
- 1E-38 into COMP-1: now -1426.
- FETCH LAST with an error: now the error, was "no row".

Decimals into DISPLAY, .5 into PIC X, and a cut text in a host table with DBMS=V7/V8 were refused on main, so no old value there. A table "who, before, now, what to do", as `file-id.md` has, would settle this.

**Confirmed, must be corrected**
1. **COMP-2 fetched is not the nearest number at Oracle.** `sql.rs:6631` (`put_nearest`) and `sqlca.md:123` ("nearest … measured") contradict the task's own `oci-9.txt:57-59`. `SELECT 18014398509481986 INTO :D` gives `04 00 00 00 00 00 50 43` there; the nearest is `00 …`. `9.9E125` (`oci-10.txt:165`) differs too. Only .1 and other short numbers agree. We give another value with no warning. Say so in the guide, and refuse or register the numbers where it is not settled.
2. **NULL from a block or CALL.** `give_back` (`sql.rs:7235`; Java too) never calls `null_into`. With PICX=VARCHAR2, `EXECUTE BEGIN :H:I := NULL; END;` leaves the old text, while the guide's table says blanks for "NULL, with an indicator" (4-8). Case C02 names "OUT of a block"; no row or test has it.
3. **A number below 0 by RETURNING into `PIC 9(3)`.** `sqlca.md` says it is refused. RETURNING goes through the same `put_row` as a query (`sql.rs:2985-3010`), so an answer of -5 gives SQLCODE -24355 after the INSERT has run. PHV-245 tests CALL only. Correct the guide or the code, with a test.
4. **`sqlca.md:95`** lists COMP-2 under ORA-01426. The code never gives it for binary COMP-2 ("COMP-2 holds each NUMBER"), and every such fetch measured rc 0.

**Read as right**
- DISPLAY rounding, colons, -24353, -24355 and the sign of 0 agree with `oci-13.txt`, and Rust and Java agree.
- Host tables: cut from 8.1 on, refused for 8.0, tested at both.
- USQ128 is told with its message and what to do.
- `vendor/odpic-sys`: errors of FETCH LAST are kept. Asking the database again for a single row is safe, as the relative offset is computed before, and the only `fetch_array_size` I found is 1 (`sql/oracle.rs:556`).

**Notes, not holding up**
- `null_into` fills by `charset::local`, the SQLDA buffer and Java by ASCII blanks: different with CHARSET"EBCDIC".
- PHV-242, 243 and 244 have only interp tests, no Oracle program.
- An answer with `with = { C1 = 0.1 }` for a COMP-1 item may no longer match (doubt, not traced).

For `cases.md`: "A measured rule ('nearest', 'cut') is checked against every line of the probe files, not only the one that led to it."

## Review 4 (RETURN)

Second round, by reading; I built and ran nothing.

**T0912, 610d76537 on 251feb905: RETURN, one point.** It was not visible in round one: the rule is new in this commit.
1. Confirmed: the new rule of USQ132 is contradicted by the task's own probe. I compared the FLOAT 8 lines of the probes with the nearest double by script.
   - design/probes/procobol-sqlca/oci-9.txt:153, `block FLOAT 8 1.9`, gives `67 66 66 66 66 66 fe 3f`. The nearest double is `66 66 66 66 66 66 fe 3f`. So a number of 2 digits is one unit off.
   - We give the nearest one there without a word.
   - False statements: "Each number of the probes in this range is so" (crates/cobaltite-description/src/sql.rs:1051-1053), the refusal message (sql.rs:6676, CobolSql.java:11456), docs/using/input/sqlca.md:152 (zh and ja :154), the USQ132 text in docs/unspecified-behaviour.md (zh, ja) and sql.toml:993, and the comment of the test at `a_number_of_more_than_15_digits_…_usq132_4_5`.
   - Doubt: 1.9 was measured from a block only, not by a fetch. `190 * 0.01` in double gives exactly the measured bytes. If the client works that way (my guess, from one value), 13929 of the 99999 numbers 0.01 to 999.99 are not the nearest, for example 0.35, 0.57, 0.7 and 1.13.
   - To do: measure 1.9, 0.35, 0.57, 0.7, 1.13, 1.1 and 123.45 at Oracle Free, by fetch, CALL and block. Then correct the rule, or tell and register what stays open. Refusing every short decimal by default would stop many valid programs, so that choice should follow the measurement.

The first-round points are corrected: the table of changed results, NULL from a block or CALL, a number below 0 by RETURNING, and the ORA-01426 row.

Notes:
- `null_into` fills blanks by the local charset, but the SQLDA buffer (`oracle_put_row`) still uses ASCII, so they differ with CHARSET"EBCDIC".
- By its log the commit was not compiled with cargo or run: workspace check, rules, interp and Java `sql`, guide_sqlerrd, the Oracle suites and precheck are all open. It cannot be merged before that.
- The worktree now has an uncommitted change in crates/cobaltite-interp/tests/sql/cases.rs, which I did not review.
- I did not compare the zh and ja docs or the Java code with their counterparts line by line.

**T1066, e6b050d55 + 103031575: PASS.** All three points are corrected and have rows and tests: separate symbols (MIF-035, 036), `AS PARAMETER` (ISC-045, 046), and the guide limited to `>>IF` and `>>EVALUATE`.
- Note: MIF-037 (`$IF` in a copybook, `$END` in the source) is `unsettled` and is still accepted without a word. It needs a task.
- Note: the comment of `symbols` says that `--define` counts for IFDEF only, but `with_defines` sets both.

**T1067, c0e4fd871: PASS.** Both points are corrected: USR013 finds replacements which change, make or remove EXEC SQL (PCS-012 to 016, at the default and `unguaranteed`), and the guide and evidence no longer claim more than the page.
- Doubt: `at_dummy_operand` (preprocessing/replacing.rs, the colon of `(1:2)` as its own text-word) is not limited to MF, while the guide and the rows speak of MF only. Read the golden full output for other dialects. For GC, cobc 3.2 can settle it.
- Not run by its Result: interp, golden full, three_ways, Java micro_focus, precheck. The batch test must cover them.
- Open work for the PM: rows RPL-019 to 021 and SRF-043 to 045 are marked `defect`. `GOBACK. END PROGRAM X.` on one line is still a known gap.

Proposed line for cases.md: "A claim 'each measured number is so' is checked by a script over every line of the probe files: query, CALL and block."

## Review 5 (PASS)

**T1045 RETURN (small), T1081 PASS, T1082 RETURN (one point), T0922 case table: correct 6 rows first, T0912 RETURN (one word in three guides).**
I read everything and compiled nothing. I ran only cobc 3.2, main's old binary and a Python copy of the Oracle rule. T1045/T1081/T1082 is patch 7013f42ce.

**T1045: all four points of review 1 are answered, with rows** (NUM-426, 458, 500 to 509). URR068 does not stop the usual STRING forms: append at the same byte (NUM-514), other items, parts without a shared byte, BY SIZE. It is tested at both levels in the three ways. The guide says the same in en, zh and ja. Three small corrections:
1. The guide says that a shared byte "by a subscript" stops the program. `MOVE X TO I T(I)` (also ADD GIVING and REMAINDER; NUM-484, 485, 488 to 491) goes on without a word. Only `design/` tells this limit. Add it to `docs/using/overlapping-operands.md` in the three languages.
2. URR068 refuses, but its evidence says "Not searched: the web". `evidence.md` asks for that search first.
3. `crates/cobaltite-native/src/strings.rs:97-98`: `ctx.fail` returns `!`, so `return false` after it is an "unreachable statement" warning. Remove that line. I saw no compile error.
- Note: URR068 stops when that item's turn comes, after earlier items were moved. The guide's headline says "before the statement changes anything".

**T1082: the subscript point is answered (NUM-510), but a function as delimiter is still evaluated again, in run only.** Missed before.
- `crates/cobaltite-interp/src/strings.rs`, in the loop: `None => self.text_of(d, …)`.
- Program (GC): X=`b,cbd,e `, D=`,`: `UNSTRING X DELIMITED BY FUNCTION LOWER-CASE(D) INTO D Z Y`, with Z and Y PIC X(4).
- cobc 3.2 and main give `[b/cbd /e   ]`. By reading, run with the patch splits again at `b` and gives Z=`c`. Compiled keeps the first value, and so does Java here. Java evaluates the function again when an INTO item can touch X or a delimiter item (`held` in java `strings.rs`).
- Keep the text of a delimiter which is no item, and add a row.

**T0922 case table: the other pages I opened support their rows, but these are called open and a page settles them** (all Enterprise Developer 2.1 unless named):
- 782 and 784: HRLHLHPDF40S (VALUE OF). HRLHLHPDF405 is BLOCK CONTAINS. The item's content is the external name, and the item must be in WORKING-STORAGE. FILE-ID "cannot be used" when ASSIGN has a name, so 784 is a refusal.
- 739: READ of a sequential file has no PREVIOUS (diagram of HRLHLHPDFB02), and START is "not available" for it (HRLHLHPDFC05). Refused.
- 781: the diagram of HRLHLHPDF209 does not underline FILE, so it is an optional word: same as 219.
- 773: HRCDRHCDIR3Z: 39 by default. FILES-040 to 042, 284 and 285 already have this for other key differences; add only the split key.
- 779: `fhorgs` SE says "the OPEN statement causes a x"0D" to be written", without excepting EXTEND. Use it, or say why not.
- 744: `fhscod` SE also has RT210 "File is closed with lock" = 38, not tied to OPEN. That is the same kind of inference as 743 (35), so treat both alike.
- 761: supported by the diagram, as only the indexed format has WITH SIZE.
- Open as stated: 738, 759, 760 and 783. I did not check 746, 748, 749, 750 or the six rows accepted without a word.

**T0912: the conversion is right; one false statement in the guide.**
- Must: `docs/using/input/sqlca.md:152` (zh and ja :154) says that 12 / 7 is 20 units **above** the nearest number. It is 20 **below**: `oci-9.txt:48-50` has `c7 b6 …` against the nearest `db b6 …`. 1.9, .35 and .7 are above, as told. With that word changed it is a PASS; I need not see it again.
- My own copy of the rule gives all 10194 values of `oci-16.txt`, and all 49 FLOAT values I could parse from oci-4, 9, 10, 13 and 14.
- Outside the measured set:
  - 39/40 digits: only the first 9 pairs count, so the cut to 38 digits changes nothing. Tested by each way a value comes.
  - Negative: the sign is put on at the end.
  - Near 0 and large: measured from 1E-130 to 9.9E125 for COMP-2.
  - COMP-1: 1.2E-38 and 3.4E38 fit, and 1E-38 is -1426. The exact borders between are assumed, the same in Rust and Java.
- Rust and Java: same steps, same order of additions, same limits, by reading.
- USQ132: no mention is left in the worktree, whose diff is the patch.
- Change table: old and new value and what to do are there, with a tested example (1.89 to 1.90). I read en in full, and ja and zh only in part.
- Note: the comment of `asOracle` in `Cobol.java` names `design/probes/procobol-sqlca/floating.py`, which does not exist; it should be `m16.py` and `oci-16.txt`.
- Not run here: the new Oracle program hostfloat-digits, the changed long-comp1, long-comp2 and long-second, and the Java `sql` tests.

Proposed line for `cases.md`: "An operand which is read again in a loop: also as a function, whose argument the loop changes."

## Review 6 (RETURN)

T0912 step 3, change alone (step3-alone-after-floating.patch): **RETURN, short: 4 points.** Reviewed by reading. I also ran the Java `numberOfColumn` on byte texts, and one DISPLAY with main's binary. No cargo, no Oracle; m17.py has not run.

**Must correct**
1. **Rust and Java differ for texts that are not ASCII.**
   - Java `numberOfText` (CobolSql.java) reads the bytes as ISO 8859-1, so 80 to 9F count as control characters. Rust `number_of_text` (sql.rs) looks at the decoded characters.
   - Java, by trial, NLS_LANG JA16SJIS: '東' (93 8C) and '・' (81 45) are **refused**; '漢' is -3400. Rust by reading gives -3400 for all three.
   - The other way round, U+3000 (81 40, or E3 80 80 in UTF-8) is -3400 in Java, while Rust refuses it as a form not measured.
   - This contradicts Java's own comment "Bytes which are not ASCII are in no number". The shared table has only ASCII texts, and the Java test uses only `Value.text`, never `Value.chars`.
   - Correct: one rule for any character outside ASCII in both. Add lines for these texts, given as bytes.
2. **`oracle/hostmanyrows.out` is wrong, so PHV-067 fails at its first run.** C-ED is `-(6)9`, so `DISPLAY "#" C-ED` gives `#  -2112` (two spaces; tried with main's binary). The file has three.
3. **Behaviour inferred from no page is stated as fact, or not told.** The task file says so itself; the guide, design page and case table do not.
   - sqlca.md (en, zh, ja): "A DATE ... column is SQLCODE -932", without exception. With NULL in the DATE column the code gives indicator -1 or ORA-01405, and with no row 1403. The same holds for RAW, ROWID, CLOB, TIMESTAMP. If Oracle checks the types before the value, this is a wrong result without a word.
   - `SELECT 5, SYSDATE INTO :A, :B`: A gets 5. Also inferred.
   - PHV-250 is `ok` and "measured", but oci-10.txt has no array. SQLERRD(3) = 1 is a reading of 7-6.
   - Correct: run m17.py before the commit, or refuse NULL and no row there (the types are known from the query). At least add rows as `unsettled` and say it in the guide.
4. **Change table of sqlca.md, line 201 (all three languages).**
   - It stands under "had another result without a word", but these programs stopped with a message. Change the sentence or move the row.
   - It names only CHAR, VARCHAR2 and DATE. RAW, ROWID, CLOB, TIMESTAMP and INTERVAL change too.
   - It promises "the number, or -3400 or -932". Other forms ('5.'), and the errors of a release before 23, still stop. "What to do" should name `TO_NUMBER`.
   - The UNSAFE_NULL change has no row: a compiled program stopped at the statement and now goes on until it looks at the item. The same for the other items of a block after ORA-01405.

**Your questions**
- Same rule: yes for ASCII, all 36 lines of the table. Otherwise point 1.
- Measured: the forms, -3400, and -932 with its type names are in oci-10.txt, and the guide names 23.26.4. The decimal comma is from 4-31 only, and the table's header says so. sqlca.md cites the page, which is right.
- Refusals: form, NVARCHAR2 and SQLERRMC are each reached by a program, in all three ways. LONG and BINARY_DOUBLE have only the table test. "Before 23" is tested only by calling `number_of_column` / `numberOfColumn` with 19. That is the place of the refusal, but the way from the server's version to it is not tested. With only Oracle 23 here I accept that; the row should say so.
- Compile errors: I found none in Rust (borrows of `db` and `self.columns`, moves of `Put`, closures, imports). The Java sources compile here with javac 17.

**Notes, not holding**
- `columns_of` drops an error of the database (`.ok().flatten()`), and the program then stops with "needs a number, not a text". Java names the error. Tell it in Rust too.
- UROWID: by reading, Rust takes `OracleType::Rowid` as DTYRID, while Java knows only "ROWID" and would refuse. Not tried, and oci-10.txt has only ROWID.
- For the PM: the forms and the errors before 23 are points no page settles, but they are plain refusals without a code, and docs/evidence/sql.md says the web is not searched yet. Search, then register, or decide that "not yet" is enough.
- PHV-146 (5-4 "undefined" against 4-8 "blanks"): refusing at the look is sound, and the row names both pages.

**Proposed line for cases.md:** "A rule on the characters of a text, written twice: also with bytes which are not ASCII (SJIS trail bytes, U+3000, UTF-8), given as the database gives them, not as a Java String."

## Review 7 (RETURN)

T0912 step 3, second review (only my four points), by reading. Verdict: RETURN, small. The four points are answered in the code and Rust and Java agree. Two corrections are left, in docs, rows, a message and tests; no change of the design. They need no third look from me if the PM checks them.

**To correct**
1. The guide tells the cursor case as if it was measured (rest of my point 3).
   - m17.py defines the columns before the execute, so ORA-00932 was measured for that order only. For a Pro*COBOL cursor (OPEN without defines, then FETCH) it is inferred. m18.py has this case and was never run. Only design/probes/procobol-sqlca/README.md:33 says so.
   - docs/using/input/sqlca.md (en, zh, ja), the bullet "A DATE, TIMESTAMP, … is SQLCODE -932 … measured with 23.26.4", and "it is so for a NULL and for a query without a row too": add that this was measured for a query whose columns are defined before it is executed, and that a FETCH of a cursor is taken to be alike and is not measured yet.
   - PHV-261 says "by SELECT INTO and FETCH" and cites oci-17.txt. FETCH is not in that file, and hosttextnum.cbl fetches only a DATE with a value (cursor E), no NULL and no query without a row. Split the FETCH part off as inferred and test it, or remove it. The probes README should name PHV-261 beside m18.py.
   - docs/evidence/sql.md, "ORA-00932 comes when the query is executed", needs the same limit.
2. The FETCH after one which ended with -3400 or -932 is refused as USQ117, and this is neither told nor tested (missed before for -3400; for -932 it is new).
   - Scenario: a loop fetches '1', 'x', '3' into a number, tests SQLCODE, skips the bad row and goes on. The program ends at the next FETCH.
   - The message (crates/cobaltite-description/src/sql.rs:6402, CobolSql.java:12051) says "ended at a row whose number its host variable cannot hold", which is false here. `what` of USQ117 in crates/cobaltite-rules/unspecified/sql.toml:852 has the same words.
   - The guide has the USQ117 line (sqlca.md:127, zh and ja 129) only under numbers too large. Add it to the new bullets for texts and dates and to the two rows of the change table: CLOSE and OPEN again, or `TO_NUMBER` in the query.
   - The only database test is fetch-after-too-large.cbl (PHV-174). Add one program for each code and a row.

**The four points**
1. Not ASCII: answered. I compiled the Java runtime with javac 17 and ran the probe of texts_into_numbers.rs: all 62 lines of texts-into-numbers.tsv give the expected column. The Rust side I only read.
2. hostmanyrows.out: answered, `#  -2112` has two spaces.
3. -932 for NULL, without a row and in `SELECT 5, SYSDATE`, and the array of PHV-250: the code, hosttextnum.out and oci-17.txt agree. Open only for the cursor, see 1 above.
4. Change table: answered in en, zh and ja. All types are named, `TO_NUMBER` is there, UNSAFE_NULL has its row, and the heading says when the program stopped.

**Rust and Java alike**
- Both check the types before the first fetch at the same three places: SELECT INTO, FETCH of a cursor (after the end of a FOR UPDATE cursor), and FETCH of a cursor variable. The texts are the same, and both mark the cursor as stopped.
- One difference: where the first row has an error of its own beside a DATE column, Java gives that error and Rust -932. The design page tells it; the guide does not. A note, no hold.

**Not checked**
- No cargo and no database: the Rust table test, hosttextnum*.cbl and text-number-*.cbl were not run by me. All rows for the database are `(ignored)` tests, so they need the Oracle run of the batch.
- The staged tree equals step3-with-floating-on-610d76537.patch apart from its `index` lines. The guide_sqlerrd.rs change is in the floating patch, not in step3-alone, so step3-alone needs that one first.

**Proposed line for cases.md**
"A new error of a FETCH: what the next FETCH of that cursor does (refused, or which row), its message, guide line and test; and whether the measurement defined the columns before or after the execute."

Trial files: /tmp/claude-1000/s/124976812947/scratchpad/t0912r4/. Nothing in the repositories was changed.
