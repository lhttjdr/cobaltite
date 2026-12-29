---
id: T0907
title: PL/SQL interpreter with a database - failed blocks, territory, time zones, DDL, procedures of the database
short: PL/SQL 解释器连数据库
batch: 296
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-ora-296
branch: none (detached at refs/join296/29; patch ~/.cobaltite/patches/batch296/upl005-oracle/)
depends: [T0659, T0906]
claims: [cobaltite-plsql, cobaltite-plsql-base, crates/cobaltite-description/src/sql/interpreted.rs]
size: M
estimate_h: 4
actual_min: 320
progress: 100
updated: 2026-12-29
---

## Brief

Defects 5, 6, 7, 8 and 11 of T0873 (task file, by number, with programs), all with `plsql = "interpreter"` and `connect`. 5 and 8 leave wrong data in the database: first. Each is compared with `plsql = "database"` on Oracle Database Free. Also: messages of cobaltite-plsql contain ids of ledger tasks; take them out.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 17:57 → 18:37 procobol-engineer (Oracle failures of the first full test of batch 296)
- 2026-12-29 16:02 → 16:09 procobol-engineer (the six on the merged SQL tree, about 1 min for each)
- 2026-12-29 14:52 → 14:55 procobol-engineer (rebase of the six, about 1 min for each)
- 2026-12-29 12:40 → 13:18 procobol-engineer (compile and tests of the six, about 6 min for each)
- 2026-12-29 12:27 → 12:42 procobol-engineer (the join of the six, about 3 min for each)
- 2026-12-29 03:06 → 03:18 procobol-engineer
- 2026-12-29 03:28 → 05:32 procobol-engineer (T0906 beside it until 03:50)
- 2026-12-29 09:00 → 09:23 procobol-engineer (review 1, points 2 to 9; no machine)
- 2026-12-29 09:23 → 11:16 procobol-engineer (reviews of T0907, T1051, T1053; machine from about 10:00 to 11:10)
- 2026-12-29 11:16 → 11:42 procobol-engineer (the last run read; review 3; with T0908 and T0937)

## Cases

Interpreter with `connect`, unless said. "As database" = what `plsql = "database"` gives, measured first. LR = PL/SQL LR 23, SQ = SQL LR 19.

| # | Situation | Expected | Source |
| --- | --- | --- | --- |
| 1 | INSERT; block INSERT + unhandled exception; COUNT | only the row before the block | LR 12 Unhandled Exceptions; measured |
| 2 | the same block with its own COMMIT, ROLLBACK, SAVEPOINT, ROLLBACK TO before the exception | as database | measured |
| 3 | CALL of a stored subprogram which raises | undone | as 1 |
| 4 | EXECUTE IMMEDIATE of a block which raises, the outer block handles it | the inner block's rows undone, the outer's kept | measured |
| 5 | a local subprogram raises, handled by its caller | rows stay | LR 12 |
| 6 | FORALL with a missing element: unhandled, handled | undone; rows before it stay | LR 12-28 |
| 7 | a savepoint of the program before a failed block; SET TRANSACTION after a good block without SQL | ROLLBACK TO works; no ORA-01453 | measured |
| 8 | refused block | nothing left | ours |
| 9 | INSERT; CREATE [OR REPLACE] PROCEDURE, FUNCTION, PACKAGE, BODY; DROP; ROLLBACK | the row stays | SQ COMMIT |
| 10 | the same where the CREATE or DROP fails (ORA-00955, ORA-04043, no name) | as database | measured |
| 11 | a refused CREATE | no commit | ours |
| 12 | CREATE of a unit which does not compile, with and without connect | SQLCODE 0, SQLWARN0/5, 01000 | G 10.2, 6-16, 8-9 |
| 13 | CALL and use in a block of it; CREATE OR REPLACE with a good text; DROP | ORA-06575; refused or PLS-00905; works; works | measured |
| 14 | NLS_LANG with JAPAN, GERMANY: DATE and TIMESTAMP to text, text to DATE, SELECT INTO a DATE, number with decimal comma, currency, day of the week | as database | GUID-86A29834; measured |
| 15 | ALTER SESSION SET NLS_... by the program, by EXECUTE IMMEDIATE in a block, then conversions in the same and the next block | the new format | SQ ALTER SESSION |
| 16 | two connections (AT) with other formats; a new CONNECT | each its own | ours |
| 17 | date language other than AMERICAN with MON, DAY, AM; NLS_COMP, NLS_SORT, NLS_CALENDAR, NLS_LENGTH_SEMANTICS other than the default | refused where it matters | ours |
| 18 | no connect, territory other than AMERICA in NLS_LANG, a conversion by the default format | refused, or as measured | ours |
| 19 | time zones after EXECUTE IMMEDIATE of a block without them; a stored unit with time zones called by a block without them | run | LR 8 |
| 20 | CALL, call in a block, function in an expression, package member, DROP of a unit which only the database has | refused with its name, plsql = "database" | ours |
| 21 | the same name nowhere | ORA-06576, PLS-00201, ORA-04043 | measured |
| 22 | NULL host variable in USING IN OUT of a nested block | as database | measured |
| 23 | `:1 := SYSDATE` with NLS_LANG US7ASCII | as database | measured |
| 24 | PIC N bind of more than 8191 characters | as the database path | measured |
| 25 | RAW too long at the end | refused (PLB-009): both paths | - |
| 26 | text of 32767 in NLS_LANG, more in the set: LONG message; 32766 | names plsql = "database" | T0570 review 2 |
| 27 | BULK COLLECT INTO a field (SELECT, FETCH, RETURNING); constant record; NOT NULL field | measured by the reviewer | T0570 review 2 |
| 28 | USING IN OUT V(1) of a table of RAW; BULK COLLECT INTO a scalar field | runs; ORA-06550 | T0570 review 2 |
| 29 | IN OUT argument after an exception | point UPL002 of T0909, waits for its branch | LR 9 |
| 30 | messages | no ledger ids | - |

Java: the interpreter is not there; does not apply.

## Log
- 2026-12-29 14:55: rebased on 9e17b6ef0 (sql-tree-295), branch t0907-to-t0665-296-wip, 14 commits, not compiled there; patches and the tests to run: ~/.cobaltite/patches/batch296/t0907-to-t0665 (tests.txt). The tested tree on the old base stays as t0907-to-t0665-295.
- 2026-12-29 13:18: compiles without warnings, also with the feature oracle; corrections in 40b15461a. Without a database: rules, parser, semantics, golden full, plsql, unspecified, graph and json (names with sql, password), compile (REF DATA) green; interp sql 422/426, java sql 458/462, description 98/99, compile examples_of_openesql red: all of the base, corrected uncommitted in koopa-rs-t0971-check. No Oracle run yet: after the rebase.
- 2026-12-29 12:42: in one tree with the others, commits b4e03e846, b3c2f7caf, 31f96b6f9 (T1051 and T1053: a0d4f0860) in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree.
- 2026-12-29 03:16 Measured on Oracle Database Free 23.26.4 by JDBC (scratch `t0907/P.java`, `j.log`): a failed block or CALL undoes what it did since its start or its last COMMIT/ROLLBACK, also a block of EXECUTE IMMEDIATE which the outer block handles; a local subprogram and the rows before the missing element of a handled FORALL stay; SAVEPOINT and a block without DML do not begin a transaction (SET TRANSACTION after them runs). CREATE and DROP commit, also with ORA-00955, ORA-04043 and errors of compilation, but not ORA-04050 (no name). Invalid unit: CALL ORA-06575, block PLS-00905, invalid package body ORA-04063. DBMS_SQL.PARSE of `BEGIN name; END;`: PLS-00201 only for a name which is not there. Territory: formats, numeric characters, currency and D differ (JAPAN RR-MM-DD, GERMANY DD.MM.RR and `,.`). No code yet.
- 2026-12-29 03:18 Paused: the review of T0906 first.
- 2026-12-29 05:25 Code, tests, tables and docs written, not committed. Run k5 on i-0df59ad9d056aa3b5 (Oracle, both sets): cobaltite-plsql, interp `--test sql` (339) and cobaltite-rules ok; description lib with Oracle 118 of 119, the one (ORA-06512 line of a CALL) corrected after it, not run again; cli Oracle suite: failures to be looked at, other suites ran in the same database.
- 2026-12-29 05:25 A CALL which NO_DATA_FOUND ends: no error by ODPI-C and JDBC. The guides (Pro*COBOL 19, 6.8.2.2) do not say which SQLCODE Pro*COBOL gives; open.
- 2026-12-29 05:31 Run k5 stopped at the end of the machine's slot, the cli Oracle suite not finished (log: scratch `t0907/k5-saved.log`). Failed so far, without details: `in_java_with_the_database`, `with_the_database_and_with_the_answers` (probably the expected file of the new `plsqltran`, corrected since), `a_host_table_which_a_block_only_gives_values_t0656`, `a_host_table_of_raw_in_a_block_t0656`, `an_element_of_a_host_table_sized_to_it_t0569` (perhaps the packages CBL_T0656K and CBL_T0569K, which another suite made in the same database at the time; not shown). Next: `k6.sh` on the next Oracle machine, those five on their own first. Nothing committed until it is green.
- 2026-12-29 05:32 After run k5, neither compiled nor run: tests and rows for three refusals (PID-031 to PID-033), four unreachable messages made internal errors, `plsqltran` raises TOO_MANY_ROWS, docs in three languages.
- 2026-12-29 06:46 Blocked: waits for a machine with Oracle (05:32 to 06:46 waiting, not counted). HEAD b89bea34f, all work uncommitted; copy with the new files: /home/demo/.cobaltite/t0907/wip.patch, log beside it.

- 2026-12-29 09:23 Points 2 to 9 of review 1 written on tree 1b40d86ae in koopa-rs-t0907-on-join. Nothing compiled or run: only rustfmt as a parse check and `precheck.py text` (clean).
- 2026-12-29 11:10 Machine i-00fed5add32d3fd2d, Oracle in both sets. The five red tests pass, each alone. The comparisons with Oracle then found five defects, corrected: static SELECT INTO of a column with a time zone refused always; such a column into DATE or TIMESTAMP was ORA-01830 with a whole format; the width of L counted characters; FM left zeros in years; ORA-24344 was told for the next CREATE or DROP too (only where nobody took the warnings).
- 2026-12-29 11:10 Measured (docs/evidence/plsql.md, plsql-host-variable-in-out): a host variable in USING IN OUT keeps its old value in the program. Refused.
- 2026-12-29 11:20 Last run on 1221a18fc: `_as_in_the_database` with Oracle, both sets, 4 of 4; plsql 85 of 85; interp sql 387 of 388 and java sql 420 of 421, the one red in each `returning_into_descriptor_10_17_10_18` of the base; guide_sqlerrd 6 of 6; java unspecified 2 of 2.
- 2026-12-29 11:42 Review 3 answered in 1deb5a6a5, not compiled: patch ~/.cobaltite/patches/batch294/join-sql/18-t0907-upl005.patch.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.
- 2026-12-29 18:37 Four Oracle tests of the full test of batch 296, patch against refs/join296/29: ~/.cobaltite/patches/batch296/upl005-oracle/upl005-t0908-on-join296-29.patch.
  - UPL005 was wrong by our text rule: Oracle (both sets, optimize level 0 to 3) goes by the statements which ran, and does the same in a block of EXECUTE IMMEDIATE. `measured` follows it now; a bind variable of such a block is refused by default too. USING OUT in the text of a block is an OUT position (ORA-06536, 06537).
  - T0570 test: its host variable in USING IN OUT is refused by UPL005 (T0907), not by T1051/T1053: the test sets `measured`. `a_text_bind_of_a_block...`: one value too many in the list, from the join.
  - T0908 test: ELEM(1) got no value, so ORA-01405 is right (USQ034); the test gives a value to ELEM(1).
  - Red of the tree too: cli probing_ourselves, settings_and_commands_of_the_guide_on_calls, lint_flow_analyze_and_format_with_a_rule_file.
  - Green: plsql all; interp upl00 3; java unspecified 2; Oracle in both sets: upl005, _t0570 4, plsql_cases 18 of 19 (the one, upl005, green after the correction), t0908 1. Red of the tree, as in the full test: 4 of cobaltite-rules.

## Result

Blocked: needs about 30 minutes of a machine with Oracle. Commit aaa3f319a; patch `~/.cobaltite/patches/batch294/join-sql/16-t0907.patch`.

Causes of the five red tests:
1. `a_host_table_which_a_block_only_gives_values_t0656`: passes unchanged; why it was red before is not shown (another suite in the same database is a guess).
2. `a_host_table_of_raw_in_a_block_t0656`, `an_element_of_a_host_table_sized_to_it_t0569`: task ids taken out of the Rust messages only; the Java messages and the tests follow now.
3. `with_the_database_and_with_the_answers`: a panic with USING DESCRIPTOR and a refusal of FOR, both of join step 02, corrected there; `plsqltran` had no description of answers and raised ORA-01422, which another step refuses, so it raises ZERO_DIVIDE now (program and expected output changed).
4. `in_java_with_the_database`: the same two causes.

Review 2: 1 done (PID-045). 2 above. 3 point UPL004 (PID-049, 050). 4 refused without SYYYY (PID-046, 047).

Tested, both character sets:
- the five tests and `the_territories_of_nls_lang_upl004`: pass.
- description library with Oracle: 123 of 126; the three failures are the comparisons whose defects are corrected above. After it `create_and_drop_of_units_commit_...` passed; `a_block_which_fails_...` and `conversions_by_the_formats_...` have not passed yet.
- cobaltite-plsql 85 of 85 (before the last commit); interp sql 387 of 388, the one is `returning_into_descriptor_10_17_10_18` of the base, corrected in the join worktree since; rules, java unspecified, cli guide_sqlerrd, compile, input pass.

Not run:
- FM with YY and RR (last change, not compiled).
- the two comparisons above; interp, java and guide tests after the refusal of USING IN OUT.
- the cli suites oracle, sjis, settings as a whole: stopped at 11:10 after 10 tests, all passed.
- precheck.sh (its text part has no finding).

To run: `cargo test -p cobaltite-plsql`; `COBALTITE_ORACLE_SUITES=plsql bash tools/oracle-test.sh _as_in_the_database`; `-p cobaltite-interp --test sql`; `-p cobaltite-java --test sql --test unspecified`; `-p cobaltite-cli --test guide_sqlerrd`; `COBALTITE_ORACLE_SUITES="oracle sjis settings" bash tools/oracle-test.sh`; `tools/dev/precheck.sh 6bb293871`.

At the merge: copy `~/.cobaltite/patches/batch294/reference/oracle/` (five pages) into reference/ and S3; README and SHA256SUMS have their rows.

Affected: programs with `plsql = "interpreter"`: docs/using/input/interpreters.md (en, zh, ja), "Who is affected". New: a host variable in USING IN OUT is refused.

Open: which SQLCODE Pro*COBOL gives for a CALL ended by NO_DATA_FOUND (UPL003). ORA-06512 has no name of the unit. USER_ERRORS lacks the errors of units of the interpreter. Other Java messages still have task ids (T0605, T0551, T0526).
Review 3: a bind variable of a block of EXECUTE IMMEDIATE is no host variable and is not refused (PID-054). For one of the program it is the point UPL005: refused by default, `measured` keeps the old value, `unguaranteed` gives the new one of the manual, both with a warning (PID-051). `USING IN OUT :1(2)` runs by the page (PID-055). The Oracle test compares 15 blocks; the nested form and the element are not measured yet.

Affected by it: docs/using/input/interpreters.md, the row of USING IN OUT (en, zh, ja).

## Added by the PM

Open points 2 to 5 of T0659 (its Result): NULL host variable in USING IN OUT of a nested block; `:1 := SYSDATE` with NLS_LANG US7ASCII; national binds of a fixed size; a RAW still too long at the end of a block.

## Added by the PM

From "Review 2" of T0570, "May follow" 1 to 4: LONG check before `grown` (32767), tests and rows for BULK COLLECT into fields, states of plsql-binds.tsv, two refusals where Oracle answers.

## From T0909

PLS-106: an OUT or IN OUT argument keeps its value after a subprogram ends with an exception; the PL/SQL Language Reference 23, chapter 9, calls it undefined. Use the point UPL002 of T0909.

## From T0906

The interpreter still gives an error, not the warning (SQLWARN0/5, SQLSTATE 01000, SQLCODE 0), for its own invalid unit.
- 2026-12-29 06:47 pm: blocked: needs a machine with Oracle (1.5 h left). First the five red tests alone.

## Review 1 (RETURN)

T0907, first review by reading: **RETURN**. I ran nothing; nothing here is confirmed by a run. Paths are in /home/demo/Workspaces/koopa-rs-t0907-plsql-db/crates.
1. State: nothing is committed, the code after run k5 was never compiled, and 5 cli Oracle tests are red without a cause. A pass needs a commit with its counts.
2. Wrong result, `transacted` (cobaltite-description/src/sql/interpreted.rs): marks are cleared only when COMMIT succeeds. With a DEFERRABLE INITIALLY DEFERRED constraint, `BEGIN INSERT …; COMMIT; END;` fails with ORA-02091 and Oracle rolls the transaction back. `end_block` then goes to a savepoint which is gone: the program is refused with ORA-01086 instead of getting -2091. Ask for the open transaction after a failed COMMIT too, as after failed DDL. Add a row and a test.
3. Wrong values without a word: the formats are forgotten only when the text begins with ALTER SESSION (`is_alter_session`, cobaltite-plsql/src/run.rs:1028, `split_whitespace`). Missed: `/* x */ ALTER SESSION …`, which `first_word` would see, and EXECUTE IMMEDIATE 'CALL DBMS_SESSION.SET_NLS(…)' or of a database procedure which alters the session. Use the lexer, and read formats and zones again after each CALL sent to the database.
4. Without `connect`, an ALTER SESSION in a block which an answer takes changes nothing: `known` takes `options.formats` again, so later conversions keep the old format silently. Refuse it or say so; the guide is silent too.
5. CREATE does not ask the database for the name; only DROP and uses do (`knows`). CREATE PROCEDURE of a name which the database has gives 0, where Oracle gives ORA-00955; OR REPLACE hides the database's unit. Refuse by name or tell it in the guide; add a row and a test.
6. PID-028 (TIMESTAMP WITH TIME ZONE before 1950 loses the century) is known wrong data, given with only a guide line. Refuse until it is done, at least where the session's format has a two-digit year.
7. SQLCODE 0 of a CALL ended by NO_DATA_FOUND is accepted with no page and no full search. Do the search; if it stays silent, register a point (refused by default, `measured` with the warning), tested at its place at both levels. No point is registered in this task, so there was no second level to check.
8. Tests and table: PID rows say compiled "read", and none names `plsqltran`, the only compiled test. Most rows rest on ignored Oracle tests, so name them in the run. `messages_have_no_ids_of_tasks` finds only T0ddd (T1051 passes) and skips oracle.rs and to_database.rs.
9. Guide: en, zh and ja agree, but no page says who is affected, old and new. Missing: OR REPLACE with other parameters now replaces (was an overload); a bad unit is now a warning (was -6550); CREATE and DROP now commit; NLS_LANG now changes formats; an END without `;` is no longer completed. The task's Result has no Affected. ja has both プロシージャー and プロシージャ.
Sound by reading: savepoints of nested blocks and of the program, state per connection (dropped at CONNECT and disconnect), a refused block undone to its last COMMIT. Java: no PL/SQL interpreter, does not apply.
Conflicts: `git apply --check --3way` of the uncommitted diff on koopa-rs-join-sql-294 reports them in interpreted.rs, to_database.rs, cobaltite-plsql lib.rs, packages.rs and run.rs, design/cases/plsql-binds.tsv, and interpreters.md in ja and zh.
- T0909: `Options`, `Interpreted::new`, `Session` fields, UPL002. A CALL ended by NO_DATA_FOUND must leave no `undefined_binds`.
- T0911, T0933: new `Database` methods (`parse`, `connected`, `fetch_until_error`) beside `open_of_block`; the test database `InSet` needs both sets. Check that the COMMIT of CREATE and DROP reaches T0911's rule for FOR UPDATE cursors, and that PREPARE of CREATE PROCEDURE never goes to the database.
- T0934: to_database.rs and interp cases.rs. After the merge compare the lists of `fn` names.

## Review 2 (RETURN)

Verdicts: **T0907 RETURN. T1051 RETURN. T1053 PASS BY READING, with points. T1021 (6d62cb777) PASS.**
Everything is by reading; I ran nothing. T0907, T1051 and T1053 have no compiled commit in what I read, so they still need one with its test counts.

T0907: RETURN
1. **Bug, wrong century without a word** (rest of old point 6). `clock_columns` (`crates/cobaltite-plsql/src/run.rs:1109`) stops at the first FROM. In `SELECT SYSTIMESTAMP FROM DUAL UNION ALL SELECT TS FROM T` the column counts as the clock, so a TS of 1924 passes in the default two-digit format. Return false when a set operator follows; add a row beside PID-041.
2. Old point 1 is open: the five red Oracle tests have no cause yet. Old points 2 to 5 and 7 to 9 are answered.
3. Doubt: without `connect`, territory formats are measured values ("No manual lists the values") used with no warning and no registered point. Needs your decision.
4. Doubt, minor: `tells_all` accepts `YYYY`, so a BC year in a column with a time zone loses its era.

T1051: RETURN (0 given where the pages have an error)
1. **Bug.** After `DISCONNECT ALL`, `SET CONNECTION A` takes 0 from `other-sql`, and `connections_after` makes A live again, so later statements get 0 and not -19701. yfj1742952516683: the name "must match the connection name specified in a previous CONNECT statement". ODBC refuses it (`to_odbc.rs:1505`). The guide's "until the next CONNECT or SET CONNECTION" is wrong too.
2. **Bug.** While another connection is left, a statement or OPEN `AT A` after `DISCONNECT A`, and DISCONNECT of an unknown name, get 0: only `Connections.none` is asked.
3. **Unsupported expected result.** `CONNECT A, CONNECT B, DISCONNECT B, DELETE` expects 0 in `statements_after_the_last_connection_ended...`. No page says which connection is current then; ODBC refuses it.
4. **Code against design.** CLOSE of a cursor ended by SYNCPOINT or DISCONNECT gets 0. The design page says FETCH and CLOSE are both refused; only FETCH is.
5. OES-048 (`unsettled`): a statement prepared before DISCONNECT still runs after a new CONNECT. It is neither refused nor registered; ODBC refuses it.
6. Evidence: USQ064 now also covers `other-sql`, but its record in `docs/evidence/sql.md` has manual pages only, no web search.

Right: cursors of other connections stay untouched, with and without AT; Rust and Java have the same rules. The commit of autocommit mode still marks cursors of every connection; that only refuses more.

T1053: PASS BY READING
NULL without an indicator agrees with wyi1742952484157: 0 without ANSI92ENTRY, -19425 with it, 22002 and SQLWARN2 in both; Rust and Java equal. No wrong result found. To correct:
1. The guide says an answer of its own decides, but with ANSI92ENTRY an explicit `sqlcode = 0` with a NULL still becomes -19425: `null_fetched` looks at `code == 0`, `rows_discarded` at `tells_code`. Correct one and test it.
2. Evidence: USQ084 now covers a NULL together with a cut, but its `searched` text lacks wyi1742952484157, and the new section of `sql.md` has no web search.
3. Your decision: -19519 is inferred from the Db2 mapping (rbd1742951809525); the SQLCODE page hqm1742952528237 does not list it. The docs say so, the run gives no warning.
4. Missing cases: FETCH into tables with a NULL in a middle row under ANSI92ENTRY; ANSI92ENTRY without a connection (-19701 or -19519).

T1021: PASS
All nine points of review 3 are answered, with case programs behind the MLT rows; the 203 of MLT-071 agrees with HRCLRHCALL74.
- `stands_in_for`: right. It is set only without a storage dialect (`main.rs:937`), and a named `--rules` replaces it. Tested both ways for ACU and ISO:2002. Projects have no ACU dialect.
- LIB-060: row and guide (en, zh, ja) agree on exit code 42. LIB-145: its case program has the Java refusal.
- Doubt, missed before: UCA042 to UCA044 rest on a web search "in English … no browser" (`docs/evidence/micro-focus.md`, `mf-library-text-logic`). The rule asks for a real browser in English, Japanese and Chinese. The `searched` text of UCA044 also omits HRCLRHCALL74 and 75. No wrong result: the default refuses.

**Not verified:** T0907 `stored.rs`, `oracle.rs`, `functions.rs` and `packages.rs` for the most part; zh and ja sentence by sentence; T1021's test counts, which I took from its task file.

## Review 3 (RETURN)

Verdicts: T0907 (aaa3f319a) RETURN, one small point plus an open test state. T1051 PASS and T1053 PASS (1221a18fc), once their ODBC tests have run. All by reading; I compiled and ran nothing and changed no project file. Counts below are from the task files.

**T0907: RETURN**
1. **Valid nested code is refused, and the message is false there.** crates/cobaltite-plsql/src/run.rs:5196 refuses every bind in USING IN OUT, at any depth. In a block of EXECUTE IMMEDIATE the bind is not a host variable but the USING argument of the outer block.
   - Program: `DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE 'BEGIN EXECUTE IMMEDIATE ''BEGIN :B := :B || ''''!''''; END;'' USING IN OUT :A; END;' USING IN OUT V; :1 := V; END;`
   - It gets "a host variable in USING IN OUT … leaves the old one in the program", though V is a variable of the block, which is the remedy the message gives.
   - docs/evidence/plsql.md measured only a bind of the program. Measure the nested form on Oracle Free, then refuse only what was measured (or word it for the nested case). Add a row beside PID-051 and a test.
2. **Not ready by its tests** (from its Result):
   - The last change (FM with YY and RR) was never compiled.
   - `a_block_which_fails_leaves_nothing_as_in_the_database` and `conversions_by_the_formats_of_the_session_as_in_the_database` have never passed. 26 or so of the PID rows marked "ok" or "refused" rest on those two.
   - The interp, java and guide tests have not run since USING IN OUT was refused, and precheck.sh has not run.

Review 2 of T0907:
- Point 1 (UNION after SYSTIMESTAMP) is answered: PID-045.
- Point 2 (five red tests): four have a cause. `a_host_table_which_a_block_only_gives_values_t0656` passes unchanged and its cause is a guess. Watch it in the full run.
- Point 3 (territory formats) is answered by UPL004, refused by default, tested at its place and at `measured`.
- Point 4 (era) is answered: SYYYY is required, PID-046 and 047.

Notes on T0907:
- **For your decision:** the manual says a host variable in USING IN OUT gets the new value, and programs relied on that before. Refusing it because Oracle Free differs is the careful choice, and the guide tells old, new and remedy. It is not a registered point, so nobody can choose the manual's behaviour.
- An element of a host table, `USING IN OUT :1(2)`, still gets the new value (sessions.rs:759). I found no measurement for that form; measure it with point 1.
- `SET TRANSACTION` as the first statement of a block gets a savepoint before it (interpreted.rs, `Control::of`). Whether Oracle accepts that is shown only by the case "set transaction in a block", in one of the two tests not yet green.
- Savepoints, failed COMMIT, DDL in a block, ALTER SESSION (no commit) and private temporary tables read right.

**T1051: PASS.** All six points of review 1 are answered, in Rust and Java with the same rules:
- SET CONNECTION never revives an ended connection, and a missing name is USQ072, or -19702 for DISCONNECT and CONNECT RESET.
- After the current connection ends: USQ130. A statement prepared before the end: USQ131. Both are tested at the default, `measured` and `unguaranteed`.
- CLOSE of a cursor closed with its connection is refused, with a test. The compiled program is tested for five of these refusals.
- The web search is recorded, and says which engines did not answer. The guide tells old, new and remedy in English; zh and ja have the same points (I compared only the point numbers, not the sentences).
- Note: a statement which succeeds before the first CONNECT counts as another connection. After DISCONNECT of the only named one, the program then stops with USQ130 instead of getting -19701. This is documented (OES-046).

**T1053: PASS.** The points of its review are answered:
- An answer with `sqlcode = 0` keeps 0 with a NULL under ANSI92ENTRY.
- The cases of a NULL in a middle row and of no connection are there, and USQ084 names wyi1742952484157 and the web.
- -19519 stays inferred from the Db2 mapping. The guide says so.

**To run before the merge**
- T1051 and T1053: `tools/odbc-test.sh`. Without a driver the `through_odbc` tests skip and still pass, so grep for "Skipped".
- T0907: the commands in its Result, with both Oracle character sets.
- `returning_into_descriptor_10_17_10_18` was the one failure left in interp and in java. Its Result says the join tree corrects it; confirm it there.

Proposed line for cases.md: "A rule for a host variable in a PL/SQL block: does it also catch the binds of a nested EXECUTE IMMEDIATE, which are variables of the outer block?"

## Commands for the Oracle run (T0907, T1051, T1053, T0908, T0937, in one go)

One tree has all: /home/demo/Workspaces/koopa-rs-six-296 (staged, not committed, on the merged SQL tree of batch 296, with T1007, T0627 and T0665 too: their steps are in T1007, "Commands"; compile once). `M` is a machine with both databases. In this order, one at a time; stop at a compile error of 1.

```
# 1. compile, warnings, the tests without a database, Unspecified.java and the diagram pages
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo check --locked --workspace --tests --features cobaltite-description/oracle 2>&1 | tail -40; export KOOPA_JAVA=$HOME/koopa; cargo test --locked --no-fail-fast -p cobaltite-plsql -p cobaltite-rules -p cobaltite-description; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql; cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified; cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_sqlerrd --test compile'
# 2. the new points and sizes, with both databases (description library)
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'until [ -e /run/oracle-ready ]; do sleep 2; done; export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=plsql RUST_TEST_NOCAPTURE=1 bash tools/oracle-test.sh _upl00'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=plsql bash tools/oracle-test.sh _t0570'
# 3. the changed programs of the command line, run and Java
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh in_a_block'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh _t0908'
# 4. everything, once 1 to 3 are green
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES="plsql oracle sjis settings" bash tools/oracle-test.sh --no-fail-fast'
# 5. ODBC (T1051, T1053): the script installs unixODBC and PostgreSQL with sudo; "Skipped" in the output is not a pass
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'bash tools/odbc-test.sh'
# 6. before the review
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'tools/dev/precheck.sh 71a5ff7b3'   # after the commit; it then checks the SQL tree too
```

- 1: if only the Java unspecified test is red, `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` writes the rows of UPL005; copy crates/cobaltite-java/src/Unspecified.java back.
- 2: `a_host_variable_in_using_in_out_upl005` prints Oracle and the interpreter for each block. What differs in the nested form or in `:1(2)` is refused or given as measured then; PID-054, PID-055 and docs/evidence/plsql.md get the result.
- 3: `host_tables_of_string_varchar_and_charz_in_a_block_6_11` shows a STRING or VARCHAR table for a parameter TABLE OF CHAR: ORA-06550 with PLS-00306 expected in run and Java. If the JDBC driver gets it through, Java differs from Oracle's own client: tell it, no refusal by us.
- 7, a measurement, in a tree of its own (nothing of it is merged): a CHARF element which a block gives its full length (ORA-06502 at 2000, 2001, 3000, 8001; ok at 8000, 32767), and a STRING table for TABLE OF CHAR, both sets, each NLS_LANG. A task follows from the result: if the elements' state (NULL, short) or RPAD decides it, it is of Oracle and is refused or told; if the bind size decides, `table_size` is corrected.

```
git -C /home/demo/Workspaces/koopa-rs worktree add --detach ../koopa-rs-measure-charf 43121110d
python3 - <<'P'
f='/home/demo/Workspaces/koopa-rs-measure-charf/crates/cobaltite-description/src/sql/oracle.rs'
s=open(f).read(); a='    /// Oracle, and the interpreter beside it with a connection of its own'
assert s.count(a)==1; m=open('/home/demo/.cobaltite/patches/batch295/t0937-t0908/measure-charf-and-string.rs').read()
open(f,'w').write(s.replace(a,m+'\n'+a))
P
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-measure-charf 'until [ -e /run/oracle-ready ]; do sleep 2; done; export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=plsql RUST_TEST_NOCAPTURE=1 bash tools/oracle-test.sh measure_charf_given_and_string_to_char 2>&1 | grep -a "#C\|test result\|error"' > /home/demo/.cobaltite/patches/batch295/t0937-t0908/measured-charf.tsv
```

## Review 4 (PASS)

By reading only: nothing compiled or run. T0928 left to a590a9906d74e9161, as you said.

**Verdicts: T0907 RETURN (one red test; the code is right). T0908 RETURN (one refusal). T0937 RETURN (three points).**
I found no compile error in the Rust and Java parts I read (borrows in `check_using`, `executed_block`, vendor/oracle).

**T0907, 1deb5a6a5**
1. **Red test.** crates/cobaltite-interp/tests/sql/cases.rs:2566, `nested`: the inner text is `BEGIN :B := new; END;`, with `new` unquoted. The block gets ORA-06550 instead of the expected SQLCODE 0 and `new`. It needs `''''new''''`, as crates/cobaltite-plsql/tests/sessions.rs does with `''''!''''`.
- Right: `Inner` is set for every block of EXECUTE IMMEDIATE, so review 3 point 1 is answered. UPL005 is tested at its place at refuse, measured and unguaranteed. I saw no clash in PID-051, 054, 055.
- Note: at `measured`, a value given before the EXECUTE IMMEDIATE or in an untaken branch is not measured yet (evidence/plsql.md says so). PID-054 and 055 are "ok" but "not measured yet". The ignored Oracle test covers all of these; run it before the merge.

**T0908, f393de8e7**
1. **Refusal without a test at its place.** CobolDatabase.java, `executeBlock`, `givenOverDriver`: Java refuses a block that *gives* an element of 32767 bytes. The tests only call the helper and compare the wrapped text. PLB-071 cites `an_element_of_a_host_table_sized_to_it_t0569`, but its 32767 "java" cases have `gives = 0` and are refused before the block. Missing case: `:ELEM(2) := RPAD('c', 32767, 'd')`, by element, database in AL32UTF8.
2. **The same message can be false.** It says "what the block did is taken back". With `INSERT …; COMMIT; :ELEM(2) := RPAD('c', 32767, 'd');` the INSERT stays. Say "since its last COMMIT", also in PLB-071 and design/plsql-binds.md.
- Right: `given_bytes`/`givenBytes` and `table_size`/`tableBytes` have the same rules and numbers. The LONG limit is 32768 in every set. The third hexadecimal table is consistent both ways.

**T0937, 58f190ae9**
1. **The second try hides the program's own error (run).** to_database.rs, `executed_block`: `if !not_compiled(&again) { done = again }` also takes a *refusal* of the second try.
   - Program: NLS_LANG US7ASCII at AL32UTF8, S a STRING table with 3000 bytes in S(1), `BEGIN :N := LENGTH(:S(1)) + NO_SUCH; END;`.
   - First try: ORA-06550. Second try: `short_char` refuses. The program ends with "goes as a CHAR … set NLS_LANG" instead of getting SQLCODE -6550.
   - This contradicts PLB-075. Test case "wrong" misses it, because there the block only *gives* S(1).
   - Correction: try again only where an `or_char` table is passed whole, as Java does (`passedWhole`). If the second try is refused, the first error should not be lost.
2. **False message in Java.** CobolDatabase.java:3023-3029: any ORA-06550 in a block that passes such a table whole is blamed on the parameter type.
   - Program: `P(:S)` with a correct TABLE OF VARCHAR2 parameter, then `K := NO_SUCH;`. Java stops with "the parameter needs a table of VARCHAR2"; run gives -6550.
   - `lines().findFirst()` shows only "ORA-06550: line 1, column 7:", so the real PLS text is lost. Show the whole message, and refuse only for PLS-00306.
3. **Red test with the JA16SJIS database.** apps/cobaltite-cli/tests/oracle.rs, `host_tables_of_string_varchar_and_charz_in_a_block_6_11`: with NLS_LANG also JA16SJIS, Java takes the RAW route and refuses every whole table before the block ("other than by its elements", `wrapped`).
   - Case `varchar2` expects 3000. Cases `char` and `varying-char` expect the "which run tries with a table of CHAR" text. All three fail.
   - PLB-073, PLB-074 and the guide rows "TABLE OF VARCHAR2: runs" and "uses it in Java: runs" need this exception, in en, zh and ja.

**Your questions**
- **Can the block run twice?** Not in the normal case. An ORA-06550 from a nested EXECUTE IMMEDIATE carries ORA-06512, in Oracle and in our interpreter, and is not tried again.
  - Doubt: ODPI-C cuts error texts at 3072 bytes (`DPI_MAX_ERROR_SIZE`), and ORA-06512 comes last. A nested text with about 20 long errors could lose it, and the block, with any COMMIT in it, would then run twice. Restricting the second try as in point 1 makes this much rarer; also treat a text of about 3072 bytes as "ran".
- **Padding:** right. STRING and VARCHAR come back unpadded; after a second try they are padded as before. The guide tells old and new.
- **CHARF:** still a CHAR of its bytes. New: over 8001 bytes in another set it is refused before the block. 8002 to 32766 is not measured, and the docs say so.
- **Rust and Java:** same mapping of Table 6-1; they differ in points 2 and 3.
- **For your decision:** run accepts a STRING table for a TABLE OF CHAR parameter without a word, though Table 6-1 makes it VARCHAR2 and Oracle gives ORA-06550. A warning would be more honest.

**Proposed line for cases.md:** "A second try after an error: what if the second one is *refused*, or fails for another reason? The program must still get the first error; and how is it known that nothing of the first ran (cut messages)?"

- 2026-12-29 11:53 Review 4 corrected: c1460f8cc (`''''new''''` in `nested`), on top of T0937 in koopa-rs-t0908-binds. Not compiled.
