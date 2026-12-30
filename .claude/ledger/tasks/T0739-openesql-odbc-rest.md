---
id: T0739
title: OpenESQL through ODBC - WHERE CURRENT OF and CALL in dynamic SQL, DESCRIBE CURSOR, other FETCH forms, BEHAVIOR=UNOPTIMIZED, SQLCODE for a missing table
short: ODBC 其余写法
state: ready-to-merge
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0739-describe
branch: t0739-abe
claims: [to_odbc.rs, odbc.rs, odbc/driver.rs, DESCRIBE in ir/src/sql.rs]
batch: 302
size: M
estimate_h: 4
actual_min: 84
progress: 100
depends: [T0685, T1164]
---

## Brief

Refusals of valid code: `to_odbc.rs` 1799, `openesql.md` 467 (check first which of the list still hold), `done/T0539-*.md` line 58, `done/T0512-*.md` line 58, and USQ113 for a missing table in SQL Server and Db2 (`done/T0616-*.md` line 144).

## Cases (before the code)

Pages of Visual COBOL 12.0 unless told. "ODBC": run and compiled, as Java has no OpenESQL through ODBC (T0514). "answers": all three ways.

| No | Input | Expected | Page |
|---|---|---|---|
| A1 | EXECUTE IMMEDIATE, and PREPARE and EXECUTE, of UPDATE or DELETE WHERE CURRENT OF an open cursor, ODBC | goes to the driver as written, at the current connection; SQLERRD(3) as the static one | bmh1742952517431, fut1742952514698 |
| A2 | the same, no such cursor at the server | the error of the driver, -10000 | the same; hqm1742952528237 |
| A3 | the same, a cursor of the program open and declared in lower case with NOCURSORCASE | refused at EXECUTE, as the static one: no page tells its name of ODBC | bmh1742952517431 |
| B1 | PREPARE '{call P(?, ? out)}', EXECUTE USING :A, :B | runs; :B gets the value; an OUT item is not read before | dbdyna (NX 3.1 to 5.1, SE 2.0 to 5.1), BKDBDBDYNAS015 (ED 2.3) |
| B2 | IN, INPUT, OUT, OUTPUT, INOUT after a marker | as after a host variable | the same |
| B3 | FOR :N EXECUTE S USING tables | once for each row, OUT into the elements | the same |
| B4 | EXECUTE IMMEDIATE '{call P()}' | runs | ezh1742952515167 |
| B5 | CALL without braces, PREPARE and EXECUTE IMMEDIATE | refused: "must be enclosed in braces" | dbdyna |
| B6 | a marker with CURSOR | refused: a result set of Oracle as a parameter | dbdyna, iaq1742951816041 |
| B7 | a cursor of a prepared call, OPEN USING, FETCH to 100, CLOSE | rows; OUT parameters at CLOSE, as the static one | dbdyna, HRDBRHESQL0L |
| B8 | B7 declared SCROLL ... FOR READ ONLY | as B7: the example of the page has it, and the result set is "forward only read only"; KEYSET and the like stay refused | dbdyna, yiw1742952217328 |
| B9 | a prepared call which gives a result set to EXECUTE; markers and USING not equal; DESCRIBE of a prepared call | USQ112; USQ064 refused at every level for a call; refused, not yet | yiw1742952217328 |
| C1 | DESCRIBE CURSOR of an open cursor, static or prepared, ODBC | the SQLDA as DESCRIBE of the statement has it, USQ074 and USQ075 too | elf1742952514882 |
| C2 | the same with the answers of a description | `columns` of the answer of its query | the same |
| C3 | the cursor is not open, both ways | refused: "The name of an open cursor", and no SQLCODE for another | elf1742952514882 |
| C4 | DESCRIBE CURSOR with another precompiler | refused as before | - |
| D1 | FETCH ABSOLUTE, RELATIVE, CURRENT, BEFORE, AFTER | stays refused: not on the page | wyi1742952484157 |
| D2 | FETCH PREVIOUS | stays USQ046 | wyi1742952484157 |
| E1 | UNOPTIMIZED, a cursor neither FOR UPDATE nor FOR READ ONLY, or FOR UPDATE, no scroll option | DYNAMIC, or FORWARD where the driver has no DYNAMIC; LOCKCC, or READONLY where it has no LOCKCC for that type | uqa1742952474083, xoy1742952517047, lao1742952516598 |
| E2 | E1 with ESQLVERSION=2.0 | KEYSET and OPTCC | the same |
| E3 | UNOPTIMIZED, FOR READ ONLY | forward and read only, as before | GUID-643BE97C (ED 2.3) |
| E4 | UNOPTIMIZED, a scroll option in DECLARE CURSOR | that type, the concurrency of E1 | vrs1742952484075 |
| E5 | FETCH PRIOR where E1 gives FORWARD (psqlODBC) | the error of the driver | xoy1742952517047 |
| E6 | SET SCROLLOPTION, SET CONCURRENCY through ODBC | stays refused: they change the cursors declared after them at run time | xoy1742952517047, lao1742952516598 |
| F | a missing table with SQL Server and Db2 (42S02) for USQ113 | done already: the error of the statement; unit test only | hqm1742952528237 |

## Time
- 2026-12-30 14:33 → 15:20 procobol-engineer (round 2 of the code, with T1212; one half each)
- 2026-12-30 13:40 → 14:32 procobol-engineer (review 2 of B and A; T1212 in the same session)
- 2026-12-30 12:48 → 13:32 procobol-engineer (slices B and A)
- 2026-12-30 01:59 → 02:20 procobol-engineer (slice C, review answered)
- 2026-12-30 01:19 → 01:58 procobol-engineer (slice C, code; worktree ../koopa-rs-odbc298)
- 2026-12-30 00:05 → 00:22 internal-designer (slice C; T1153 in the same session)
- 2026-12-30 00:25 → 00:31 internal-designer (review points of C and T1153)
- 2026-12-29 12:04 → 12:24 docs-writer (shared with T0970: only the case table)

## Log
- 2026-12-30 23:33 procobol-engineer: take-over with T1212 after the pause: 6c69c2f98 on t0739-abe carries T1212's rounds 2 and 3 and the fix that `other-sql` does not hide the refusal of `with`; no change of T0739's code or tests. Red 2 of the trial tree (`rows_and_lines_agree`, DFL-970/971) is the merge resolution of ef40240a2: this branch has only DFL-989/990/992.
- 2026-12-30 15:58 procobol-engineer: round 2 answered, 36686c79b: the lowering puts the result of the cursor of a static call first in `uses`, in the order of the text; selfcheck/T0739-matrix.tsv has all 257 cells with the place in the code; every cell with one item twice has a test (ODY-070 to 077) or is refused or not read. No further fault of the kind. ODBC 97/97, precheck of de0139603 against 80e02642d ok.
- Found, not of this task: an SQLDA entry of SQLTYPE 500 or 501 is read and written big-endian (`in_sqlda`, Repr::WholeBinary), so a COMP-5 item at SQLDATA gets 256 for 1 (seen through ODBC), though the guide says COMP-5 for 500 and 496.
- Found, not of this task: with the answers of a description a static CALL reads a parameter with OUT, and its indicator, before the call; through ODBC it does not (flow_trace: the graph has no read).
- 2026-12-30 14:32 procobol-engineer: review 2 answered, 4d02d21a0: by position (Answer::back, places_of), EXECUTE IMMEDIATE discards OUT and INOUT with 0, FOR below 0 and above the tables, the guide; rows ODY-060 to 068. ODBC 96/96.
- Open: with the answers of a description a static CALL P(:N:IA, :N:IB OUT) whose answer sets N takes the first use, so IA becomes 0 and IB stays (run, compiled, Java); a dynamic call takes the right one (OES-074).
- 2026-12-30 13:32 procobol-engineer: hand-over of the code of B and A: 7e03a98e8, bab999b94 in t0739-abe. ODBC with PostgreSQL 94/94, precheck ok (interp sql 480, Java sql 522, description 106, rules 45, run results 0 changed of 48277). selfcheck/T0739-code.tsv whole.
- Found, not of this task: a subscript of a host variable in USING of EXECUTE and OPEN is dropped without a word: `EXECUTE S1 USING :T(2)` is run for the whole table T (T(1), T(2)), and `:A:IND(2)` takes IND(1) as its indicator. Tried with answers, main of today: ~/.cobaltite/scratch-moved/T0739/ind/d.cbl, e.cbl. The grammar puts the subscript into `plsqlArguments` beside `hostParameterSpecification` (SQL.kg, parameterList). With INTO it is "not understood".
- Found, not of this task: with the answers of a description EXECUTE of a prepared `{call P(? out)}` gets 0 from other-sql and the OUT item keeps its value without a word, and `sets` is refused there (run and Java; study, section 3).
- 2026-12-30 12:50 PM decisions: claim run only (compiled is T1154, the docs stop saying it); A: a dynamic WHERE CURRENT OF goes to the current connection as written, the driver answers (replaces the decision of 2026-12-29); a CALL without braces is refused with its page; E stays refused, not now; FETCH ABSOLUTE stays. Order B, then A.
- 2026-12-30 12:49 procobol-engineer: slice C is on main with its review (81fcab8a3, caac30234, 53a20e324; nothing left over). New branch t0739-abe from main 3a76b547c in the same worktree, for A, B, E.
- 2026-12-30 02:24 procobol-engineer: 53a20e324: -19516 of an answer closes nothing (Rust, Java); OES-058.
- 2026-12-30 02:20 procobol-engineer: review of slice C answered, caac30234: a failed OPEN of OpenESQL ends the old entry (`closed_by_failed_open`, Java alike); OES-057, ODD-035, ODC-076. PostgreSQL 86/86, interp sql 467/467, Java sql 508/508. Precheck to its end: also red are `compile::a_table_of_tables_is_no_host_table` (red on be4a2960f too, run there) and `results`, 15 programs without EXEC SQL (not run on the base).
- 2026-12-30 01:58 procobol-engineer: 81fcab8a3, slice C done, ready for the code review.
- 2026-12-30 01:41 procobol-engineer: the trial on PostgreSQL 16 confirms the design in every case (first sizes 0, 0, 7, 28, 40, 0; X 28,6; X + 0 scale 0, then 3; UnknownSizes restored): no fallback. Code (run, Java), 8 tests with answers, 3 with PostgreSQL, compiled program, graph test, guide and points in three languages written; first test run on.
- 2026-12-30 01:19 procobol-engineer: slice C started in koopa-rs-odbc298 (branch odbc298); first the trial.
- 2026-12-30 00:33 internal-designer: round 2, item 1 corrected, 6928c252c; T1164 before C.
- 2026-12-30 internal-designer: review points of C corrected, 1dbcbb534 (ODC-036, 068 to 075 new). psqlODBC keeps the first description of a table column, so UnknownSizes=1 is set at OPEN, before any other SQLDescribeCol, not at DESCRIBE CURSOR. Rests on the finding "COMMIT at B marks cursors of A" (ODC-074): to be done before.
- 2026-12-30 internal-designer: slice C designed: design/openesql-describe-cursor.md, design/cases/openesql-describe-cursor.tsv (ODC-001 to 035, 050 to 067), first commit of t0739-describe. No cargo run; design_cases rules checked by hand and precheck text.
- 2026-12-30 PM: this task is slice C (DESCRIBE CURSOR); design next. Shares execSQL files with T0913: coded on the joined tree after it. Two PostgreSQL trials named in studies/T0739.md belong to its unit tests.
- 2026-12-29 PM: decisions on studies/T0739.md: slices C, A, B, E in this order; DISCONNECT first as T1153; compiled programs through ODBC are T1154, until then "not yet" and told; E alone, with FOR UPDATE a point after a web search; A at a closed cursor or another connection as in static SQL; FETCH ABSOLUTE with answers stays.

- 2026-12-29 12:24 docs-writer: case table written; no code, as no new task starts before written work is on main (PM). The worktree has only the T0970 patch.
- Noticed, note only: through ODBC a parameter "? CURSOR" would go to the driver as an input marker with the word behind it (`odbc::call_of`); B6 refuses it.
- 2026-12-26 18:40 pm: created from the pass of T0724.

## Result
- After review 2: 4d02d21a0; T1212 is 80e02642d in the same branch. Precheck of both against bab999b94 ok.
- Slices B and A: branch t0739-abe (from main 3a76b547c, worktree koopa-rs-t0739-describe): 7e03a98e8 (B, calls), bab999b94 (A, WHERE CURRENT OF). Design: design/openesql-odbc-dynamic.md, rows ODY-001 to 058. ODBC suite 94/94 with PostgreSQL. Slice E is not done (decision of the PM); D and F need no code.
- The table of B and A above is replaced by the rows ODY: A1 to A3 by the decision 4 (a), B9 as written.
- Slice C: 81fcab8a3 on odbc298 (worktree koopa-rs-odbc298). DESCRIBE CURSOR with answers (run, compiled, Java) and through ODBC (run). All 62 rows ODC have a test. Slices A, B, E are open.
- Trial: the design holds, no fallback; its measured values are in the design.
- Rows changed against the passed design: ODC-021 (COMMIT closes for certain; "may have closed" comes only where the name of the connection is not known, CONNECT ... AS :NAME:I); numeric_precision has the server as an argument.
- Tests: PostgreSQL 85/85, interp sql 465/465, Java sql 506/506, description lib odbc 34/34, compiled_programs_do_what_run_does ok, graph test ok. Red only by the base: PHV-405, PHV-407 twice, UAR020.

## Review 1 (RETURN)

**T0739 C, DESCRIBE CURSOR: RETURN. T1153, DISCONNECT: RETURN.** Checked by reading only (pages, code, psqlODBC source on `main`); nothing was run. `to_odbc.rs`, `driver.rs` and `connections.rs` are under `/home/demo/Workspaces/koopa-rs-t0739-describe/crates/cobaltite-description/src/sql/`.
**T0739 C** (`design/openesql-describe-cursor.md`)
1. Certain result refused: declared NUMERIC(28+, s) need not be refused (ODC-053). `getNumericColumnSizeX` returns the declared precision before it looks at UnknownSizes; with UnknownSizes=1 only an undeclared column gives 0. The driver takes this per connection: SQLSetConnectAttr 65542 (`SQL_ATTR_PGOPT_UNKNOWNSIZES`, also in REL-16_00_0000). Read it, set 1, describe, restore; or rule this out with a reason. A trial on PostgreSQL has to confirm it. The CAST "below 28" is also no remedy for values that need more digits.
2. Unknown passes without a word: with UnknownSizes=2 an undeclared NUMERIC gives the precision and scale of the rows read so far, with no USQ074 (listed only under "Known limits"). The method of 1 settles this too.
3. Two answers to one question: the cursor is at A and the current connection B has ended. With answers it is described (ODC-027); through ODBC it is USQ130 (ODC-060), though the design says the statement goes to the cursor's connection and its handle is there. Let `at_its_cursor()` decide at the ODBC gate as well, or give the reason. FETCH has the same split today.
4. Missing rows: through ODBC with AUTOCOMMIT (OPEN itself marks the cursor, so every DESCRIBE CURSOR is refused; the guide must say so); and, both ways, after DISCONNECT or CONNECT RESET of the cursor's connection while another one is current.
**T1153** (`design/openesql-odbc-disconnect.md`)
1. "No point after a statement which failed" (The points, ODD-014) is not true in general. After a query in the same transaction, an INSERT that fails on a duplicate key already has a transaction id; the savepoint rollback keeps it, so `txid_current_if_assigned` answers and USQ058 is asked (PostgreSQL's rules, not run). The row must name the error: one row for a conversion error (0), one for a duplicate key (the point, "wrote or locked rows").
2. Step 5 leaves a guess: do cursors that already have `ended_by` get DISCONNECT and `closed = true`? Today's code skips them (`to_odbc.rs`, `ended_by.is_none()`); the answers overwrite them (`connection_ends`). It shows with AUTOCOMMIT and ANSI92ENTRY: FETCH after DISCONNECT is -19519 or a refusal. The page closes "all cursors". Decide, add the row, and correct "CONNECT RESET does what it does now" if that changes. Also missing: FETCH of a cursor at A after DISCONNECT of the current B (next row with answers, OES-011; USQ130 through ODBC).
3. Guide: the design's list omits `openesql.md:590` (USQ131 names only CONNECT RESET).
**In order:** the cited pages say what the rows claim, where opened (not hqm's -19519, the 10.0 release notes or obl). The OPEN text (`other` plus AT) fits `find_answer`; DISCONNECT's four operands, its place above the gate, and USQ058 for COMMIT, ROLLBACK, AUTOCOMMIT and nothing changed are right. T0913 fits (`Query::Text { text, .. }`; its new field is None for OpenESQL), and T1102 does not collide. The evidence of `t1153-disconnect` must be joined before the code. Size is fine; apart from the points above a coder need not guess.
**Outside the task:** through ODBC the session does not follow the current connection (`connections_after` is skipped), so by reading COMMIT at B also marks the cursors of A as closed, and FETCH of them is refused, or -19519 with ANSI92ENTRY. DESCRIBE CURSOR would then say "which COMMIT closed", which is false.

## Review 2 (RETURN)

**Round 2. T0739 C: RETURN, for one wrong reason in a message; the method itself is right. T1153: PASS.** By reading the design and the psqlODBC source (`main`, REL-16_00_0000, REL-13_02_0000); nothing was run.
**T0739 C** (`/home/demo/Workspaces/koopa-rs-t0739-describe/design/openesql-describe-cursor.md`)
1. To correct (missed before; my round 1 said the same wrong thing): the refusal says "the driver gives those of the rows read so far". For a plain table column such as X that is false, by the fact the design now uses itself. `kinds_of` at OPEN asks for the type, so the driver keeps the catalog's description: 28 and 6 at every moment. Rows count only for a column without a table (SUM, an expression) or with UnknownSizes=2. The refusal stays right, as 28 and 6 are the driver's default and not the result's. Change the message, the decision ("two DESCRIBE CURSOR of one cursor can differ"), and the USQ074 and guide texts made from them, e.g. "the driver gives its default or that of the rows read so far". ODC-051 needs an expression beside X if it is to show a change between two FETCHes.
2. UnknownSizes at OPEN: confirmed in all three versions. SQLDescribeCol that asks for type or nullability makes `SC_describe_ok` build the column's field info, and later calls take the size from there, except with UnknownSizes=2. At DESCRIBE CURSOR the setting would therefore come too late for a table column. With null pointers for both, nothing is built, and at 1 an undeclared column gives 0 and a declared one its own precision.
3. `parses` is right: with Parse=1 the driver describes from its catalog, where an undeclared column is 28, so 28 is `NotKnown`.
4. Restoring: every way out is covered. Failure in step 1: nothing was set. In step 2: the driver's setter only assigns, so an error means it was not taken. In step 3, SQLNumResultCols included: step 4 still runs. In step 4: an error of OPEN. ODC-071 tests the normal way. The errors have no row, as no driver here gives them; the coder should write set and restore as one function without an early return.
5. The other points of round 1 are answered: the gate by `at_its_cursor()`, AUTOCOMMIT, the ended connection both ways, the CAST. The trial stays the coder's first step; T1164 comes before C (ODC-074).
**T1153** (`design/openesql-odbc-disconnect.md`): all three points are answered. Step 5 can be coded as written: `Odbc::cursor_of` and `is_open` exist. ODD-028 to 031 are right by reading. ODD-031 needs the shared gate, and the design says that whichever is coded first changes it.
**Vendor examples:** the evidence of `t1153-disconnect` settles what they prove, not the rule. Of the five, four show nothing about commit or rollback; only bmh1742952517431 needs its changes to stay, and no text supports that. The 10.0 release note and sbt1742952477048 point to a rollback, but no page says it of DISCONNECT. So `rollback` as the only value, refused by default, is right. At the default the examples still stop at USQ058, which the design says. Join that branch before the code, as the texts of USQ058 and USQ055 rest on it.

## Review 3 (RETURN)

Read only, nothing run.

**T1153, c9f8cda18: PASS.** Cursors are now selected by `Open::connection`, so CLOSE is refused and FETCH is -19519 after a failed second OPEN. ODD-032 to 034 each reach their place, after DISCONNECT and CONNECT RESET. A driver error in the middle of ALL marks the right cursors.

**T0739 slice C, 81fcab8a3: RETURN, to design (one missing case) and code. Small.**
1. Confirmed by reading: a cursor whose second OPEN failed. NOCHECKDUPCURSOR, the default, "automatically closes the cursor and then re-opens it" (ssm1742952490517), so it is closed then. `answered` returns at `ending.code < 0` and keeps the old `Open` with `ended_by` None and its `query`.
   - With answers (run and compiled; Java by the same steps): DESCRIBE CURSOR gives SQLCODE 0 and the old columns of a closed cursor.
   - Through ODBC it is refused, but as "the cursor 0 C1 is not open", with the internal key instead of the design's words.
   - Add a row for both ways. Best at the root: a failed OPEN of OpenESQL ends the old entry. FETCH and CLOSE have the same fault from the base (CLOSE through ODBC gives 0), so decide whether they go with it.
2. Trivial: a leftover blank line from the trial in `driver.rs`, `mod tests`.

**No other finding:** UnknownSizes is set back after every error of the question, with no way out in between; a failed restore is an error of OPEN or GET NEXT RESULT SET. Otherwise answers, ODBC and Java agree. Every other ODC row has a test that reaches it. Guide, USQ074/USQ130 texts and version tables are changed in en, zh, ja. ODC-021 and the `server` argument look right to me; the design reviewer decides.

## Decisions of the PM, 2026-12-30 13:25
1 (b), 4 (a), 5 (a), 7 leave; E later (own task when SET SCROLLOPTION and SET CONCURRENCY are done). Order C, B, A. Coder: worktree ../koopa-rs-t0739-describe. Points: selfcheck/T0739-points.md.
