---
id: T0906
title: Pro*COBOL - static CREATE PROCEDURE is created invalid; ALTER SESSION ends cursors; misleading message for a long value
short: CREATE PROCEDURE 丢分号
state: ready-to-merge
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0906-create-procedure
branch: t0906-create-procedure
depends: [T0659]
claims: [static DDL and session statements of Pro*COBOL in cobaltite-description, -runtime, -java]
size: S
estimate_h: 2
actual_min: 100
progress: 100
updated: 2026-12-29 04:40
---

## Brief

Defects 9, 12 and 10 of T0873 (task file, by number, with programs and pages). 9 is silent and with the default settings: a static `EXEC SQL CREATE [OR REPLACE] PROCEDURE | FUNCTION | PACKAGE | TRIGGER | TYPE ... END; END-EXEC` loses its last `;`. run and Java, both databases; every form of the statement a row in design/cases/procobol-runtime.tsv.

## Time
- 2026-12-29 01:51 → 2026-12-29 03:06 procobol-engineer (75 min in all; 30 of these went to the return of T0570)
- 2026-12-29 03:10 → 03:50 procobol-engineer, Review 1 (T0907 beside the test runs)
- 2026-12-29 04:03 → 04:35 procobol-engineer, after Review 2 (T0907 beside the test runs; about 20 min)

## Cases

Measured with the old code at FREEPDB1 (AL32UTF8), 2026-12-29 02:07. G = Programmer's Guide 10.2, LR = SQL LR 19 ch. 10.

| # | Situation | Expected | Source |
| --- | --- | --- | --- |
| 1 | static CREATE [OR REPLACE] [EDITIONABLE] PROCEDURE, FUNCTION, PACKAGE, PACKAGE BODY, END with and without the name | VALID, callable; SQLCODE 0, SQLWARN blank | G 6-15, 6-16; old: PROCEDURE and FUNCTION INVALID |
| 2 | static CREATE TRIGGER (block), TYPE BODY | VALID | measured; old: INVALID |
| 3 | static CREATE TYPE (object, varray), CREATE TABLE, CREATE TRIGGER ... CALL p | no `;` added | measured |
| 4 | static CREATE TRIGGER with :NEW | refused at check, "A OF NEW is not defined"; EXECUTE IMMEDIATE is the way | G silent: a name with a colon is a host variable |
| 5 | EXECUTE IMMEDIATE and PREPARE/EXECUTE of the same text with `;` | VALID | measured |
| 6 | the same without `;` | sent as it is: INVALID with SQLWARN5 | measured (all but PACKAGE and TYPE) |
| 7 | EXECUTE IMMEDIATE of CREATE TRIGGER with :NEW, :OLD | VALID; old: refused, "not one for one" | LR CREATE TRIGGER: they are no binds |
| 8 | a unit which does not compile, static and dynamic | SQLCODE 0, SQLSTATE 01000, SQLWARN0 and SQLWARN5 W, INVALID | G 8-8, 8-9, 6-16, Table 8-4 |
| 9 | WHENEVER SQLWARNING after it; ORACA with ORASTXTF 2 | jumps; the text is saved | G 8-11, 8-19 |
| 10 | SQLWARN after the next good statement | blank | G 8-8 |
| 11 | SQLCA copied under its name and as SQLWARN items (SQLWARN5 of the copybook) | as 8 | G 8-8 |
| 12 | an answer with sqlwarn = [5] | as 8, without SQLSTATE of its own | ours |
| 13 | plsql = "interpreter": CREATE PROCEDURE static | as before | - |
| 14 | ALTER SESSION, ALTER SYSTEM with an open cursor, CLOSE_ON_COMMIT YES and NO, FOR UPDATE | the cursor stays open; an open LOB is no reason to refuse | LR, session and system control statements |
| 15 | the same by EXECUTE IMMEDIATE | as 14 | LR |
| 16 | ALTER TABLE, ALTER PROCEDURE COMPILE, COMMENT | cursors end as before | LR, DDL |
| 17 | PURGE, FLASHBACK, ASSOCIATE, DISASSOCIATE STATISTICS (dynamic) | they are DDL: cursors end | LR |
| 18 | CREATE PRIVATE TEMPORARY TABLE without PRESERVE DEFINITION | no commit; the cursor stays | SQL LR 19, CREATE TABLE; measured |
| 19 | a value from the database longer than its host variable, no indicator, MODE=ORACLE; table with DBMS=V7, V8; Method 4 | the message names the database, not the description; from an answer it names the description | G 4-20, 5-5 |
| 20 | 1, 2, 7, 8 in run, compiled and Java, at both databases | equal | - |

## Log

- 2026-12-29 03:06 procobol-engineer: to review. precheck of e80d17e0a ok; golden full 3/3 (0 files differ); Oracle, before the commit on the same code: the_units_of_plsql…, a_longer_value_of_the_database…, refused_with_the_database, LOB tests 8/8, with_the_database_and_with_the_answers and in_java_with_the_database passed.
- 2026-12-29 03:23 Review 1: code, tests and docs of 1 to 3, the small points and USQ120 written; interp sql 337/337. The doubt about ORA-17110 holds: JDBC gives it for CREATE TABLE AS SELECT with NULLs in an aggregate (measured), corrected in Java. Moved to i-0df59ad9d056aa3b5.
- 03:50 Review 1 answered, main merged, precheck ok; state: review.

## Result

Commit 3c882c427, tip e80d17e0a (with T0570 and main). Cases: design/cases/procobol-stored-units.tsv (PSU-001 to PSU-023, a table of its own, as procobol-runtime.tsv is not on main yet), page design/procobol-stored-units.md.

- **9**: a static unit which ends with END gets its semicolon; a TYPE and a trigger with CALL none (measured in both sets: PACKAGE and PACKAGE BODY need it too, a trigger with CALL is invalid with it). Dynamic text goes as it is. A unit which does not compile: SQLCODE 0, SQLWARN0 and SQLWARN5 W, SQLSTATE 01000, WHENEVER SQLWARNING, ORACA; answers take `sqlwarn = [5]`.
- **12**: ALTER SESSION, ALTER SYSTEM and CREATE PRIVATE TEMPORARY TABLE end no cursor and pass with a LOB open; ASSOCIATE, DISASSOCIATE, FLASHBACK and PURGE do, and the text of dynamic SQL counts.
- **10**: the message names the database where the value is from it.
- **L1** (T0870): REPLACE between EXEC SQL and END-EXEC is no REPLACE statement: nothing on standard error.
- Found beside it: a dynamic trigger with :NEW was refused, by EXECUTE IMMEDIATE and by PREPARE and EXECUTE; it runs now. In a static one :NEW stays refused as not defined.

### Review 1, answered (4059587d9, tip ad8e4fa2f with main)

- **1**: DROP TABLE and TRUNCATE TABLE of a name with the prefix `ORA$PTT_` commit nothing: cursors stay, a LOB may be open; Rust and Java. With another PRIVATE_TEMP_TABLE_PREFIX the name does not tell it, so the statement counts as one which commits (guide, PSU-019).
- **2**: OpenESQL sends its text as before; test of the text sent (`a_unit_through_odbc_goes_as_it_is`).
- **3**: `sqlwarn = [5]` is refused for OpenESQL (iaf1742952518103: reserved), Rust and Java.
- **Doubt**: point USQ120 (Oracle, value `sqlwarn5`): a static CREATE of a procedure, function, package or package body sets the flag; for any other statement which compiles with errors the default stops the program after the statement, which the database has executed, `measured` sets it.
- **May follow**, all done: the trigger rule reads the text after ON (CALL as a column); EXECUTE IMMEDIATE 'COMMIT' in PSU-020; the sqlstate example; ORA-24347 measured: JDBC gives ORA-17110 for it as for ORA-24344, so Java takes no warning of CREATE ... TABLE.
- **Change for existing programs**: a dynamic CREATE PACKAGE without the last `;` was completed before and now goes as written, so the unit is invalid, and by USQ120 the program stops by default.
- Tests: Oracle `the_units_of_plsql…` 1/1 in both sets, run, compiled and Java; precheck of ad8e4fa2f ok: rules 31, unspecified_sql 32, description 89, interp sql 337, java lib 6, parser 92; java sql 369.
- **Open**: guides 10.2 (ch. 5) and 26 (5.3) say that UPDATE or DELETE without WHERE sets SQLWARN(5), where the table on 8-9 has only the compilation; not done.

## Notes for others

- The interpreter of PL/SQL gives an error for a unit of its own which does not compile, not the warning (T0907).
- SQLWARN5 follows ORA-24344, so ALTER ... COMPILE and CREATE FORCE VIEW set it too; the guide names CREATE of PL/SQL units only (8-9).
- The change in preprocessing/replace.rs is why the golden was run in full.

## Added by the PM
From the audit T0870 (its "## Defects", rows in design/cases/procobol-host-variables.tsv of branch t0870-audit-hostvars): S1 is defect 9 above (CREATE TYPE BODY and PACKAGE BODY too); L1: noise on stderr at CREATE OR REPLACE.

## Review 1 (RETURN)

T0906 at e80d17e0a (3c882c427): **RETURN**, on three small corrections. I read the code only and ran nothing.

**589ab591d:** nothing in it is missing from batch 291. It is an ancestor of 566d72cbb (merge-base is 589ab591d itself), and e5514dcee is the merge of main on top of it. It does not go beyond e5514dcee. e80d17e0a changes nothing in crates, apps, docs or design against 3c882c427.

**Before the merge**
1. `crates/cobaltite-description/src/sql.rs:1482` `definition`, and `CobolSql.java` `definition`: DROP TABLE and TRUNCATE TABLE of a private temporary table count as committing. SQL LR 19 and 23 say the opposite: DROP TABLE, "Dropping Private Temporary Tables": "will not commit an existing transaction"; TRUNCATE TABLE has the same sentence.
   - Example: `OPEN C1` (FOR UPDATE), `EXECUTE IMMEDIATE 'DROP TABLE ORA$PTT_T3'`, `FETCH C1` is treated as ended; with a LOB open, the DROP is refused.
   - Only CREATE was handled. PSU-017, PSU-019 and the guide row (`docs/using/input/sql.md:833`, zh, ja) need the two forms. The name prefix is a setting (PRIVATE_TEMP_TABLE_PREFIX), so say what holds for a prefix other than `ORA$PTT_`.
2. `crates/cobaltite-description/src/sql/to_odbc.rs:227` calls the changed `bound`. OpenESQL's static CREATE PROCEDURE, FUNCTION and TRIGGER with a block now go to SQL Server, PostgreSQL, MySQL and DB2 with an added `;`, and bind by name.
   - The evidence is for Oracle only; there is no case row, and the report names no ODBC test run. Keep the old text for ODBC, with a test of the text sent. Doubt: DB2 may reject a trailing `;`.
3. `sqlwarn = [5]` is now accepted for OpenESQL answers too (`lib.rs:1230`, `sql.rs:6372`, Java the same), resting on a Pro*COBOL page. `docs/using/input/openesql.md:200` (zh and ja :192) still says SQLWARN2 to SQLWARN4, "as for Pro*COBOL". Refuse 5 there with a test, or give a page and change the three files.

**The author's doubt (SQLWARN5 after ALTER ... COMPILE and CREATE FORCE VIEW)**
- Guides 10.2, 19 and 23 name only `EXEC SQL CREATE {PROCEDURE | FUNCTION | PACKAGE | PACKAGE BODY}`. The measurement shows that the database gives ORA-24344, not that Pro*COBOL sets the flag. So the source "measured" of PSU-023 is wrong for the flag and SQLSTATE; the same gap covers TYPE, TYPE BODY, TRIGGER and dynamic text (PSU-009, PSU-011).
- Before the merge: correct those sources, and say in the guide (three languages) that ALTER ... COMPILE and FORCE VIEW set it; only design and evidence say so now.
- PM decision: under the policy for unsettled behaviour I would register a point. That can be a follow-up, as main gives no warning at all today.

**May follow**
- `database.rs` `trigger_block` (Java `endsWithSemicolon`): the first word CALL decides. `CREATE TRIGGER R ... WHEN (NEW.CALL = 1) BEGIN ...`, or `UPDATE OF CALL`, gets no `;` and is made INVALID, with only the warning. No case.
- EXECUTE IMMEDIATE 'COMMIT' with a LOB open is now refused before it is sent (`sql.rs`, `before_commit`). Correct, but PSU-020 and its test have only DDL.
- Dynamic CREATE PACKAGE without the last `;` was completed on main and is now sent as written, so it becomes INVALID. Right by the measurement, but Result does not name it as a change for existing programs.
- `docs/using/input/sql.md:1141` (zh, ja): "`sqlwarn = [5]` gives that warning", but SQLSTATE stays 00000 unless the answer has `sqlstate = "01000"`. Add that to the example.
- Doubt: Java takes any ORA-17110 of a DDL as SQLWARN5 (`compilationWarning`), Rust only ORA-24344. CREATE TABLE AS SELECT with an aggregate over NULLs (ORA-24347) could differ; measure it.

**No fault found:** run/compiled/Java parity of the static and dynamic units, `:NEW` in dynamic triggers, REPLACE inside EXEC SQL (`--preprocess`), the message naming the database, and en/zh/ja of the changed paragraphs.

## Review 2 (PASS)

T0906, second review of 4059587d9 (tip ad8e4fa2f): **PASS**. I read the code and ran nothing. All points of review 1 are closed in Rust, Java and en/zh/ja; the merge changed nothing by hand in crates, apps, docs or design.

**May follow**
1. Doubt, `CobolDatabase.java:2166-2168`: the comment says CREATE TABLE AS SELECT is the only one of these statements which executes a query, but CREATE MATERIALIZED VIEW does too. If `CREATE MATERIALIZED VIEW M AS SELECT SUM(X) ...` over NULLs gives ORA-24347, Java takes ORA-17110 for a compile warning and stops with USQ120, while Rust goes on. Measure it on Oracle Free, then exclude it or correct the comment.
2. `docs/evidence/sql.md:824`: the web search for USQ120 was made "without a browser"; `evidence.md` asks for a real browser. The guides themselves were searched fully.
3. The ORA-24347 / ORA-17110 measurement is only in PSU-028 and the Java comment, not in `docs/evidence/sql.md`.
4. The author's open point (UPDATE or DELETE without WHERE sets SQLWARN(5), ch. 5) needs a task. Counted from 1, SQLWARN(5) is SQLWARN4, which the 8-9 table calls "no longer in use". It is older than this change.

**T0889's form.** `plsql-binds.tsv`: nothing to do. 247fa695b, already in batch292, has it converted, and this branch has not touched it since 589ab591d; keep the batch's version in the merge.
`procobol-stored-units.tsv`: ids and `file::name` are right. To convert (`design_cases` fails on the first three):
- ` (ignored)` behind each `apps/cobaltite-cli/tests/oracle.rs::...` test. No way is `yes` in PSU-004 (all `read`) and in the refused PSU-007, 020, 022, 023, 025, 027 (all `no`): put `yes` where the named test runs it, else `read`.
- PSU-027: the edition behind the ID, `iaf1742952518103 (ED 12.0 en)`.
- By the README, not the test: PSU-023 and PSU-024 rest on a point, so `unsettled`, as PLB-014 has it; PSU-028 needs `measured: docs/evidence/sql.md, ...` once point 3 is written.

## After Review 2

**For batch 292: cedafcb7f** (tip of t0906-create-procedure; e068e13ba, then the merge of 247fa695b, whose plsql-binds.tsv is unchanged).
- CREATE MATERIALIZED VIEW with NULLs in SUM, BUILD DEFERRED too, gives no warning in AL32UTF8 and JA16SJIS (JDBC, Oracle Free 23.26.4), so CobolDatabase.java stays and its comment is corrected; PSU-029, in the program of `the_units_of_plsql_which_a_program_makes_6_15_8_9`.
- procobol-stored-units.tsv in the form of T0889; ORA-24347 / ORA-17110 in docs/evidence/sql.md.
- Checks: that Oracle test 1/1 (run, compiled, Java; both sets); design_cases 4, docs_contents 3, manual_pages 3; precheck against 247fa695b ok.
- Not done: point 2, the web search of USQ120 with a browser (Playwright does not start in this session).
