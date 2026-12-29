---
id: T0907
title: PL/SQL interpreter with a database - failed blocks, territory, time zones, DDL, procedures of the database
short: PL/SQL 解释器连数据库
state: blocked
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0907-on-join
branch: detached on tree 1b40d86ae (old: t0907-plsql-db)
depends: [T0659, T0906]
claims: [cobaltite-plsql, cobaltite-plsql-base, crates/cobaltite-description/src/sql/interpreted.rs]
size: M
estimate_h: 4
actual_min: 136
progress: 90
updated: 2026-12-29
---

## Brief

Defects 5, 6, 7, 8 and 11 of T0873 (task file, by number, with programs), all with `plsql = "interpreter"` and `connect`. 5 and 8 leave wrong data in the database: first. Each is compared with `plsql = "database"` on Oracle Database Free. Also: messages of cobaltite-plsql contain ids of ledger tasks; take them out.

## Time
- 2026-12-29 03:06 → 03:18 procobol-engineer
- 2026-12-29 03:28 → 05:32 procobol-engineer (T0906 beside it until 03:50)
- 2026-12-29 09:00 → 09:23 procobol-engineer (review 1, points 2 to 9; no machine)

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
- 2026-12-29 03:16 Measured on Oracle Database Free 23.26.4 by JDBC (scratch `t0907/P.java`, `j.log`): a failed block or CALL undoes what it did since its start or its last COMMIT/ROLLBACK, also a block of EXECUTE IMMEDIATE which the outer block handles; a local subprogram and the rows before the missing element of a handled FORALL stay; SAVEPOINT and a block without DML do not begin a transaction (SET TRANSACTION after them runs). CREATE and DROP commit, also with ORA-00955, ORA-04043 and errors of compilation, but not ORA-04050 (no name). Invalid unit: CALL ORA-06575, block PLS-00905, invalid package body ORA-04063. DBMS_SQL.PARSE of `BEGIN name; END;`: PLS-00201 only for a name which is not there. Territory: formats, numeric characters, currency and D differ (JAPAN RR-MM-DD, GERMANY DD.MM.RR and `,.`). No code yet.
- 2026-12-29 03:18 Paused: the review of T0906 first.
- 2026-12-29 05:25 Code, tests, tables and docs written, not committed. Run k5 on i-0df59ad9d056aa3b5 (Oracle, both sets): cobaltite-plsql, interp `--test sql` (339) and cobaltite-rules ok; description lib with Oracle 118 of 119, the one (ORA-06512 line of a CALL) corrected after it, not run again; cli Oracle suite: failures to be looked at, other suites ran in the same database.
- 2026-12-29 05:25 A CALL which NO_DATA_FOUND ends: no error by ODPI-C and JDBC. The guides (Pro*COBOL 19, 6.8.2.2) do not say which SQLCODE Pro*COBOL gives; open.
- 2026-12-29 05:31 Run k5 stopped at the end of the machine's slot, the cli Oracle suite not finished (log: scratch `t0907/k5-saved.log`). Failed so far, without details: `in_java_with_the_database`, `with_the_database_and_with_the_answers` (probably the expected file of the new `plsqltran`, corrected since), `a_host_table_which_a_block_only_gives_values_t0656`, `a_host_table_of_raw_in_a_block_t0656`, `an_element_of_a_host_table_sized_to_it_t0569` (perhaps the packages CBL_T0656K and CBL_T0569K, which another suite made in the same database at the time; not shown). Next: `k6.sh` on the next Oracle machine, those five on their own first. Nothing committed until it is green.
- 2026-12-29 05:32 After run k5, neither compiled nor run: tests and rows for three refusals (PID-031 to PID-033), four unreachable messages made internal errors, `plsqltran` raises TOO_MANY_ROWS, docs in three languages.
- 2026-12-29 06:46 Blocked: waits for a machine with Oracle (05:32 to 06:46 waiting, not counted). HEAD b89bea34f, all work uncommitted; copy with the new files: /home/demo/.cobaltite/t0907/wip.patch, log beside it.

- 2026-12-29 09:23 Points 2 to 9 of review 1 written on tree 1b40d86ae in koopa-rs-t0907-on-join. Nothing compiled or run: only rustfmt as a parse check and `precheck.py text` (clean).

## Result

Blocked: needs a machine, with Oracle in both character sets. Patch: `~/.cobaltite/patches/batch294/t0907.patch`, on tree 1b40d86ae (join-sql 01 to 07), uncommitted. **Not compiled, no test run.** After join-sql 08 to 11 and the note it conflicts in two files, only by added lines (keep both): `guide_sqlerrd.rs` (end of the file), `sql/database.rs` (`use` lines).

Points of review 1:
1. Open: the five red Oracle tests get their causes on the machine, each alone first by `tools/oracle-test.sh <name>`: `in_java_with_the_database`, `with_the_database_and_with_the_answers`, `a_host_table_which_a_block_only_gives_values_t0656`, `a_host_table_of_raw_in_a_block_t0656`, `an_element_of_a_host_table_sized_to_it_t0569`.
2. The open transaction is asked for after a failed COMMIT too (PID-034).
3. ALTER SESSION by the lexer; formats and zones read again after it and after a CALL sent to the database (PID-035, 036).
4. Without `connect`: refused at the conversion after the program's ALTER SESSION, and at EXECUTE IMMEDIATE (PID-037, 038).
5. ORA-00955 for a name of the schema; OR REPLACE and a PACKAGE BODY of a unit of the database refused by name (PID-039, 040).
6. A column with a time zone into DATE or TIMESTAMP, and RETURNING INTO a TIMESTAMP, refused where the format leaves out a part (PID-028, 041 to 044). SYSTIMESTAMP and CURRENT_TIMESTAMP alone are taken, as they are common and their century is known.
7. Searched, silent: point UPL003, `measured` = no error (PID-024).
8. `plsqltran` named at six rows; the test of ids finds each T and four digits, in oracle.rs and to_database.rs too.
9. Guide in three languages: table of who is affected with a tested example.

Affected: programs with `plsql = "interpreter"`: docs/using/input/interpreters.md (en, zh, ja), "Who is affected", eight rows with old, new and what to do.

To run: cargo check --workspace --tests; `-p cobaltite-plsql`, `-p cobaltite-description`, `-p cobaltite-rules`, `-p cobaltite-interp --test sql`, `-p cobaltite-java --test unspecified`, `-p cobaltite-cli --test guide_sqlerrd`; with Oracle the description lib and the cli suite; precheck; commit.

Open points:
- The expected results of the new Oracle cases (failing COMMIT, whole formats, DBMS_SESSION) are compared with Oracle by the test itself; none was measured beforehand.
- `--preprocess` prints "Could not parse REPLACE PROCEDURE ..." for EXEC SQL CREATE OR REPLACE (seen with the build of main of 2026-12-29 00:53); the program runs. Not of this task.
- ORA-06512 has no name of the unit. USER_ERRORS lacks the errors of units of the interpreter.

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
