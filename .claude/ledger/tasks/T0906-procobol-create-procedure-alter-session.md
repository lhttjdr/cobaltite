---
id: T0906
title: Pro*COBOL - static CREATE PROCEDURE is created invalid; ALTER SESSION ends cursors; misleading message for a long value
short: CREATE PROCEDURE 丢分号
state: review
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0906-create-procedure
branch: t0906-create-procedure
depends: [T0659]
claims: [static DDL and session statements of Pro*COBOL in cobaltite-description, -runtime, -java]
size: S
estimate_h: 2
actual_min: 45
progress: 100
updated: 2026-12-29 03:06
---

## Brief

Defects 9, 12 and 10 of T0873 (task file, by number, with programs and pages). 9 is silent and with the default settings: a static `EXEC SQL CREATE [OR REPLACE] PROCEDURE | FUNCTION | PACKAGE | TRIGGER | TYPE ... END; END-EXEC` loses its last `;`. run and Java, both databases; every form of the statement a row in design/cases/procobol-runtime.tsv.

## Time
- 2026-12-29 01:51 → 2026-12-29 03:06 procobol-engineer (75 min in all; 30 of these went to the return of T0570)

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

## Result

Commit 3c882c427, tip e80d17e0a (with T0570 and main). Cases: design/cases/procobol-stored-units.tsv (PSU-001 to PSU-023, a table of its own, as procobol-runtime.tsv is not on main yet), page design/procobol-stored-units.md.

- **9**: a static unit which ends with END gets its semicolon; a TYPE and a trigger with CALL none (measured in both sets: PACKAGE and PACKAGE BODY need it too, a trigger with CALL is invalid with it). Dynamic text goes as it is. A unit which does not compile: SQLCODE 0, SQLWARN0 and SQLWARN5 W, SQLSTATE 01000, WHENEVER SQLWARNING, ORACA; answers take `sqlwarn = [5]`.
- **12**: ALTER SESSION, ALTER SYSTEM and CREATE PRIVATE TEMPORARY TABLE end no cursor and pass with a LOB open; ASSOCIATE, DISASSOCIATE, FLASHBACK and PURGE do, and the text of dynamic SQL counts.
- **10**: the message names the database where the value is from it.
- **L1** (T0870): REPLACE between EXEC SQL and END-EXEC is no REPLACE statement: nothing on standard error.
- Found beside it: a dynamic trigger with :NEW was refused, by EXECUTE IMMEDIATE and by PREPARE and EXECUTE; it runs now. In a static one :NEW stays refused as not defined.

## Notes for others

- The interpreter of PL/SQL gives an error for a unit of its own which does not compile, not the warning (T0907).
- SQLWARN5 follows ORA-24344, so ALTER ... COMPILE and CREATE FORCE VIEW set it too; the guide names CREATE of PL/SQL units only (8-9).
- The change in preprocessing/replace.rs is why the golden was run in full.

## Added by the PM
From the audit T0870 (its "## Defects", rows in design/cases/procobol-host-variables.tsv of branch t0870-audit-hostvars): S1 is defect 9 above (CREATE TYPE BODY and PACKAGE BODY too); L1: noise on stderr at CREATE OR REPLACE.

