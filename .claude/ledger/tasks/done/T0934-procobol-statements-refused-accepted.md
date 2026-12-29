---
id: T0934
title: Pro*COBOL statements - valid code refused, invalid code accepted
short: Pro*COBOL 语句误拒和误收
state: merged
priority: high
size: M
estimate_h: 4
owner: procobol-engineer
depends: [T0897, T0933]
worktree: ../koopa-rs-t0934-procobol-refused-accepted
branch: t0934-procobol-refused-accepted
claims: ["cobaltite-ir/src/sql.rs: cursors, databases, inline options", "descriptors, RETURNING and dynamic blocks in cobaltite-description/src/sql.rs, sql/to_database.rs, sql/database.rs and CobolSql.java", cobaltite-java/src/procedures.rs, "rollbackStatement in SQL.kg", design/cases/procobol-statements.tsv, apps/cobaltite-cli/tests/oracle-statements]
progress: 100
actual_min: 182
updated: 2026-12-29 12:48
---

## Brief

Valid code refused: SELECT_ERROR inline (PST046); a place-holder twice in a dynamic block (PST086); Java, WHENEVER DO PERFORM of a section with several paragraphs (PST008). Invalid code accepted: PST063, 064, 067, 123, 142. Wrong message: PST035 (REPLACE VIEW with --preprocess; try other SQL with REPLACE or COPY too).

Details, programs and pages: "Defects" in tasks/T0897-audit-procobol-statements.md, rows of design/cases/procobol-statements.tsv (branch t0897-audit-procobol). Each row turns from `defect` to `ok` with its test in run, compiled and Java at Oracle Free; docs in three languages where users see it.

## Cases

G = Programmer's Guide 10.2, E = Database Error Messages 19, 154-7. Each in run, compiled and Java; at Oracle but for the refusals before a run.

Refused before the run
- cursor used before its DECLARE in the source: OPEN (PST-063), FETCH, CLOSE, CURRENT OF; the DECLARE in a later program of the source → refused (G 5-10, E-18). DECLARE earlier in the source but never passed by control, and in an earlier program → runs.
- two cursors with the same first 31 characters (PST-064) → declared twice; different within 31 → two cursors; DECLARE ...A, OPEN ...B and CURRENT OF ...B with the same first 31 → the same cursor (G 5-9).
- WITH HOLD and FOR UPDATE (PST-067), FOR UPDATE OF col NOWAIT → refused (G 3-11, E-18); WITH HOLD without it, FOR UPDATE without WITH HOLD → run. WITH HOLD and CURRENT OF anywhere in the source (PST-268) → refused (G 3-16, 3-11). WITH HOLD FOR S, whose text has FOR UPDATE: the text is known at the run only, the page speaks of the DECLARE → runs as now.
- AT name without DECLARE DATABASE: CONNECT (PST-123) with AT before and AT after the user, INSERT, DECLARE CURSOR, DECLARE STATEMENT; DECLARE DATABASE after the use → refused (G 3-5, E-18, E-19). AT :hv without it → runs; declared in lower case, used in upper → runs.
- ROLLBACK TO SAVEPOINT x RELEASE (PST-142), WORK TO x RELEASE, RELEASE before TO → refused (G 3-14, E-56); ROLLBACK WORK RELEASE → runs.

Refused today, valid
- SELECT_ERROR=NO, then YES inline (PST-046); in a contained program it holds on, as options are positional (G 14-6); another value and DEFINE → refused.
- Java, WHENEVER ... DO PERFORM of a section of several paragraphs (PST-008); of one with a GO TO within it; of a section also performed elsewhere.
- a place-holder twice in a dynamic block (PST-086); three times beside another; written by the block at one appearance: USING :A, :B gives the value to its own host variable; USING :A, :A: one value for both → that; different ones, also where one is only read or gets the value which it had → USQ125, refused; `unguaranteed`: the last one written (PST-239, 262, 264 to 266, 269); one host variable for two appearances → refused (G 9-22), ran before: guide.
- EXECUTE USING DESCRIPTOR INTO DESCRIPTOR of INSERT RETURNING (PST-105); UPDATE, DELETE; two items; no USING; no row: +1403, items unchanged; NULL with REF INDICATOR -1, without -1405; OPEN of such a statement (G 10-18).
  Refused: COUNT of INTO other than the number of its host variables (USQ041); an item without REF DATA (G 10-14); no INTO DESCRIPTOR although RETURNING has host variables; INTO DESCRIPTOR of a statement without RETURNING and OPEN of a query; FOR n; more than one row.

A code of its own instead of a refusal or of 0
- SQL-02145, not allocated: GET (PST-108), SET, DEALLOCATE (PST-115), DESCRIBE, EXECUTE USING, FETCH INTO; allocated LOCAL, asked GLOBAL.
- SQL-02146: ALLOCATE twice (PST-102); after DEALLOCATE → 0; LOCAL beside GLOBAL of one name → 0.
- SQL-02147: SET VALUE above MAX (PST-110), SET VALUE 0, GET VALUE 0 (PST-111). GET VALUE above COUNT within MAX → +1403 (G 10-11); above MAX two pages differ → USQ124, refused; `unguaranteed`: +1403 (PST-254, 263). SET VALUE above COUNT within MAX stays USQ037.
- SQL-02148: SET COUNT above MAX (PST-112), 0 (PST-113), -1; COUNT keeps its old value; COUNT = MAX → 0. COUNT = 0 was accepted: guide.
- SQL-02149: DESCRIBE OUTPUT of 3 columns with MAX 2 (PST-114); as many as MAX → 0. What the descriptor has after the error no page says → its next use but DESCRIBE and DEALLOCATE refused. DESCRIBE INPUT above MAX: the message speaks of output items → refused as now.
- SQL-02150: LENGTH = 0 in SET, alone and after TYPE; nothing of the statement is set. Was accepted: guide.
- each of them with WHENEVER SQLERROR and SQLERRMC; SQLSTATE only where Table 8-4 has the code.

Other SQL with REPLACE or COPY and --preprocess: REPLACE( in SELECT and UPDATE, CREATE OR REPLACE FUNCTION, COPY and REPLACE in literals.
Number of host variables of USING (PST-084, PST-096): USQ123, refused at every level, with answers as with the database; a place-holder twice: the message names it and says what to write; EXECUTE IMMEDIATE with a place-holder (PST-267).

## Time

- 2026-12-29 07:21 → 2026-12-29 07:27 procobol-engineer
- 2026-12-29 07:40 → 2026-12-29 07:43 procobol-engineer (set aside for Review 2 of T0933)
- 2026-12-29 07:50 → 2026-12-29 08:12 procobol-engineer
- 2026-12-29 08:19 → 2026-12-29 08:35 procobol-engineer (review 1)
- 2026-12-29 08:36 → 2026-12-29 09:06 procobol-engineer (USQ125 of review 2, 08:38 to about 08:48; the rest the join of the Pro*COBOL patches of batch 294)
- 2026-12-29 09:08 → 2026-12-29 10:51 procobol-engineer (join: note on USQ115, tests on i-00fed5add32d3fd2d)
- 2026-12-29 10:52 → 2026-12-29 10:54 procobol-engineer (T0911 and T1016 on 09e9ae845)

## Log

- 2026-12-29 07:21 procobol-engineer: branch cut from 8e8f41761 (T0933, T0954: the same code of PREPARE and OPEN). No machine: nothing is run or committed until the PM names one.
- 2026-12-29 07:27 procobol-engineer: set aside for the returns of T0933 and T0954; pages, code and points read, no case table yet and no code. Found so far:
  - 10-17, 10-19, E-32: INTO DESCRIPTOR of EXECUTE and OPEN is for RETURNING, so USQ027 can be retired; the items need REF DATA (10-14); Pro*C 26 (DML Returning Clause) has more than one row as not supported by ANSI dynamic SQL.
  - Error Messages 19, 154-7: SQL-02145 to 02149; also 02150 (length 0 in SET), a neighbour without a row.
  - ROLLBACK TO x RELEASE goes into `unknown` of rollbackStatement in SQL.kg and is passed over. ORACA is the only inline option followed (`oraca_inline` in cobaltite-ir/src/sql.rs): SELECT_ERROR needs the same walk.
  - 5-9: 31 characters of a cursor name count, the same in 19 and 26. 3-5: AT :host-variable needs no DECLARE DATABASE.
  - The web for PST-084 and PST-096: Bing gives a script only generic hits, DuckDuckGo a check page, Mojeek an error page of about 400 bytes, asktom and forums.oracle.com 403; Stack Overflow by the tag oracle-pro-c has no question on it. No Playwright browser in this session. The search is not finished.
- 2026-12-29 08:12 procobol-engineer: code, rows, tests and docs written, nothing compiled in Rust and nothing run: no machine. Checked here: the Java runtime with javac, the table with its programs (212 rows), the links of the docs, the new messages the same in Rust and Java. Web search for PST-084/096 done (docs/evidence/README.md). REPLACE and COPY with --preprocess: the preprocessing grammar needs `REPLACE x BY y` or `COPY name.`, which the SQL tried does not have, so no code; PST-261 is its row.
- 2026-12-29 08:35 procobol-engineer: the 6 points, the check with answers and WITH HOLD with CURRENT OF written. Checked here: javac of the Java runtime, rustfmt reads the changed Rust files, both patches give the same tree. Not compiled in Rust, not run. Error Messages 9.2, 12.2, 19 and 21 have the same text of SQL-02147; web search at Yahoo! JAPAN by script, no browser starts here (docs/evidence/README.md).
- 2026-12-29 09:06 procobol-engineer: review 2 corrected, `~/.cobaltite/patches/t0934/review3.patch` (on the tree of T0933+T0954) and `with-t0933-t0954.patch` (on 8e8f41761). A place-holder which the block only reads gives no output; two written by the text are refused before the block; where only the result tells, the message says that the block was executed. PST-239, 269 `ok`; PST-262, 265 before the block; PST-264 for tables; new PST-270 to PST-276 (6-14, IN and OUT, INSERT rolled back, COMMIT stays). Javac passed, no Rust compiled, no test run.
- 2026-12-29 09:06 procobol-engineer: join of T0933+T0954, T0934, T0909, T0939, T1028, T0911, T1016 on 6392beb6e: `~/.cobaltite/patches/batch294/join-sql/01-` to `07-` and `commands.txt`; worktree koopa-rs-join-sql-294, staged. The seven applied in order give the tree 1b40d86ae. Changed beyond the merge: USQ115 in compiled programs stops at the look (new test in compile.rs, PHV-098); SQLWARN2 of a CREATE which PREPARE executes is in doubt at PREPARE (PHV-172); hostchar, hostcurs, hostnum and sqlrows of tests/oracle no longer look at SQLERRD(3) where USQ118 has it unknown.
- 2026-12-29 09:10 procobol-engineer: join: sqlca.md (en, zh, ja) has who is affected by USQ115, old and new, with an example and its test. Old is blank flags in every way of running: neither main nor batch 293 has USQ115, a compiled program which stopped at the statement was never in a batch. New tree of 01 to 07: 68ef1d65b. No newer patch of T0911 than review3; cargo check started.
- 2026-12-29 10:51 procobol-engineer: join 01 to 05 on branch join-sql-294 at 09e9ae845 (f677f3e98, 08ee73b8d, f97f0d338, 5e69a0ea0, 09e9ae845), without T0911 and T1016. Green without a database: check, interp sql 358, Java sql, description, rules, six test files of cobaltite-cli. 60f447a44 was red (2 tests of answers with rows and an error: the rule of the description was in 06); it is in 03 now with its refusal and test. No Oracle run of this tree. 06 and 07 for batch 295: `~/.cobaltite/patches/batch294/join-sql/t0911-t1016-corrected-on-60f447a44.patch`, commits ff7dc2a24 and d0fdfff6b. The Oracle run of the whole tree was stopped, FOR UPDATE test (T0911) red, cause not known.
- 2026-12-29 10:54 procobol-engineer: for batch 295, on no branch and not compiled: ec2df1330 (T0911) and e75cb6586 (T1016) on 09e9ae845; patch `~/.cobaltite/patches/batch294/join-sql/t0911-t1016-on-09e9ae845.patch`. By reading, the red FOR UPDATE test had three faults of its own: C4 WITH HOLD named by CURRENT OF (refused by T0934, PST-268), OPEN after a failed PREPARE, and Java started any class with a main; corrected, PHV-210 and PHV-216 too. The five join failures of T0912's report pass in 09e9ae845; usq126 and usq127 are of T1024.
- 2026-12-29 12:48 PM: closed, in main with 08ee73b8d. Left: FOR n with RETURNING into a descriptor: noted in T0913; REF DATA: T1007.

## Result

Current patch: review3 (review 2 corrected), as 02 of `~/.cobaltite/patches/batch294/join-sql/`; the rows go to PST-276. Not compiled, not run.

Written, not tested. Patches in ~/.cobaltite/patches/t0934/: `review2.patch` (and only what changed since: `review1-to-review2.patch`) on the tree of T0933 and T0954 (review2.patch), `with-t0933-t0954.patch` on 8e8f41761.

- PST-008, 046, 086, 102, 105, 108, 110 to 115 are `ok`, 063, 064, 067, 123, 142 `refused`; new rows PST-221 to PST-269.
- USQ027 is retired, USQ123 (another number of host variables in USING) registered, without a value: SQLLIB decides it, not the database.
- USQ124 (GET VALUE above MAX) and USQ125 (one host variable for place-holders which come back different) registered: refused, a value at `unguaranteed`.
- Not yet: FOR n with RETURNING into a descriptor (the sample of 10-14), a LOB in its REF DATA.

To run with a machine: cargo check --tests; procobol_statements; interpreter and Java SQL tests; description lib; semantics; cobaltite-rules (unspecified_sql, manual_pages) and java `unspecified`; docs tests; Oracle: statements_of_pro_cobol, samples_of_the_guide with COBALTITE_PROCOBOL_GUIDE; precheck.

## Notes for others

- T0911 changes `oraca_inline` of cobaltite-ir/src/sql.rs too, here renamed `inline_options`: at the merge keep PREFETCH, MEMFORPREFETCH, ORACA and SELECT_ERROR.

## Also here, from the review of T0897

PST105 INTO DESCRIPTOR with RETURNING refused (14; docs/using/input/sql.md:606 and 683 give the wrong reason), and errors with an SQL-021xx number refused as unknown or accepted in silence (15 to 18, PST102, 108, 113).

From its second review: PST084 and PST096 (too few or too many host variables with EXECUTE USING): web search, measure an INSERT, register the point. Defect 14 also touches USQ027 (inventory, unspecified-behaviour.md, sql/cases.rs:3686); 15 to 18 the list of refusals in docs/using/input/sql.md (en, zh, ja). PST113: COUNT = 0 then gives existing programs -2148: say so in the guide.

## Review 1 (RETURN)

T0934: RETURN, 6 points. By reading only; nothing compiled or run, so the results at Oracle are expectations.
Must fix:
1. GET VALUE above MAX = 1403 is a choice between two pages that disagree: Guide 10-11 (above COUNT: no data) and Error Messages 19, 154-7 (SQL-02147 names "GET or SET ... greater than MAX"). Make it a registered point, refused by default, tested at the default and another level. Now sql.md:708 (zh/ja:552) and PST-254 state it as a fact.
2. to_database.rs `to_bind` (USQ123): for `BEGIN :A := :A + 1; END;` with `USING :X` the message says only "not one for one" and cites 9-11. The page is clear (9-22: a host variable for each appearance). Cite it, name the repeated place-holder and say what to write (`USING :X, :X`). PST240.err should check that text.
3. No test with a second program or a copybook, though your case table has the first. Add: DECLARE CURSOR in a later program (refused) and in an earlier one (runs), in a copybook, in a nested program; the same for DECLARE DATABASE. By reading, the walk is right.
4. `given_elsewhere` (to_database.rs:1745, and Java) can pick one of two values silently: `BEGIN :P := 5; :P := 7; END;` with `USING :A, :A` and A = 5 gives 7, because an assignment equal to the sent value counts as unchanged; PST-262 refuses two values. Also 9-22 does not say that the written value wins (PST-239). Register both as one point; `two_values` is an unregistered refusal now.
5. USQ123 is tested at its places only at the default level (`place_holders_without_using_usq123`, PST-084, 096, 240). Add a non-default level at both places: `to_bind` and sql.rs:2638.
6. "Programs this changes" (sql.md, en/zh/ja) lacks: SET VALUE and SET COUNT above MAX, GET VALUE 0, DESCRIBE above MAX. They stopped before; now -2147, -2148, -2149 and the program goes on.
Right: the pages support all five refusals (5-9, 5-10, 3-11, 3-5, 3-14, E-18, E-19, E-57), and each is reached by an interpreter test and PST rows. I read 10.2 only, not every version. A DECLARE in a copybook, in a paragraph control never passes or in an earlier program is accepted. SQL-02145 to 02150: numbers and texts agree with the pages. Rust and Java: no difference found. The guide's other rows have old, new, remedy and example. My script over the test programs and docs found no Pro*COBOL one that lacks DECLARE DATABASE, except those meant to be refused.
Doubts:
- With answers (`--input`) I found no check for a wrong number of host variables in USING; it is only in `to_bind`. Refuse it there too, or say so in the guide.
- WITH HOLD of a cursor that CURRENT OF names: the precompiler adds FOR UPDATE itself (3-16), which 3-11 forbids. No row.
- The web search for USQ123 was made without a real browser (evidence.md). I did not check the retired USQ027 beyond the patch.
- Merge: T0911 changes the same function (`oraca_inline`, here `inline_options`); keep PREFETCH, MEMFORPREFETCH, ORACA and SELECT_ERROR.

### PM decision, 2026-12-29

GET VALUE above MAX and the two values for one host variable are registered points (refused, unguaranteed). A wrong number of host variables with answers from `--input` is refused as in to_bind. WITH HOLD of a cursor that CURRENT OF names: 3-16 with 3-11 gives the refusal; row and test.

## Review 2 (RETURN)

By reading only; nothing compiled or run.

**T0934: RETURN, USQ125 only.** My round 1 point 4 was too wide: I asked for PST-239 as a point, and that was wrong.
1. **It does stop `BEGIN :A := :A + 1; END;` with `USING :X, :X`** (PST-239), whenever the value changes. That form must run and give the written value. 9-22 asks for a host variable at each appearance, treats "input or output host variables (or both)" alike, and says "values are assigned correctly ... output (column) values are assigned to output host variables". A place-holder that is only read gives no output, so there are not two values. The Guide itself gives one host variable twice: `USING :INTTAB, :II, :INTTAB` (10.2, 6-14, and the other versions I searched). It shows no result, but the form is valid. The evidence section does not name it.
2. **Rule:** leave out appearances that the block only reads (`gives` = `Not`; `raw_reads` already asks the database for the IN parameters of a short VARRAW). If one written appearance is left, or all have one value, take it. USQ125 stays for two written appearances with different values (PST-262, 265), and for call arguments whose direction stays unknown. PST-239 becomes `ok` at the default again, and PST-269 (`:P(1) := :P(1) + 1`) too. PST-264 needs a truly open case. Add the 6-14 sample and `P(:A, :A)` with IN and OUT.
3. **Our own advice leads into the stop.** The USQ123 message for `USING :X` says "write USING :X, :X" (PST240.err), and that then stopped with USQ125. With point 2 it is right for one written appearance; for two it must ask for different host variables. Correct the guide row ("another one for each appearance which the block gives a value") and its last paragraph in en, zh and ja.
4. **The stop comes after the block has run, and the message does not say so.** The guide only says "stops after the block". Host variables stay unchanged; the database has the block's changes, and a COMMIT in the block has kept them. Two appearances surely written by the text can be refused before the block runs. Where only the result shows it, message and guide must say that the block was executed and what happens to its changes; test it with an INSERT and with a COMMIT in the block.

**The rest passes:** USQ124 (default, measured, unguaranteed), the later, earlier, nested and copybook DECLARE tests, USQ123 at every level and with answers, WITH HOLD with CURRENT OF, and the new "Programs this changes" rows. Rust and Java: no difference found. **Doubt:** the USQ123 web search still had no real browser.

**T1016: PASS by reading**, once compiled and run as its Result lists. The minimums equal today's counts (434, 96, 46; the six lists; 173; the .stage folders); I did not count the 72 inline cases. A missing guide or `.out` fails with its name, and `sample12-<case>.out` runs with T0933's loop. `pool-run.sh` has pipefail, so a missing `reference/` stops the run. It must merge after T0933, as it says. en, zh and ja agree.
