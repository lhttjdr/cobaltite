# Units of PL/SQL which a program makes, and statements which commit

## Purpose and limits

What Pro\*COBOL does with `CREATE PROCEDURE` and the like, static and dynamic, with their warning, and which statements end cursors and LOB locators by committing. The interpreter of PL/SQL (`plsql = "interpreter"`) makes its own units and is not here.

- Cases: [cases/procobol-stored-units.tsv](cases/procobol-stored-units.tsv).
- Users read [the guide](../docs/using/input/sql.md) and [the SQLCA](../docs/using/input/sqlca.md); measurements are in [the evidence](../docs/evidence/sql.md#procobol-units-of-plsql).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/sql/database.rs` | `stored_unit` (which unit a text makes), `bound` (a static text), `bound_dynamic` (a dynamic one), `Database::compiled_with_errors` |
| `crates/cobaltite-description/src/sql/oracle.rs` | Takes ORA-24344 from the warning of the driver after a statement of `CREATE` |
| `crates/cobaltite-description/src/sql/to_database.rs` | `compiled`: SQLWARN5 and SQLSTATE 01000 |
| `crates/cobaltite-description/src/sql.rs` | `definition`: whether a statement is a data definition statement which commits |
| `crates/cobaltite-java/src/CobolDatabase.java`, `CobolSql.java` | The same rules in Java |
| `crates/cobaltite-parser/src/preprocessing/replace.rs` | Leaves REPLACE alone between EXEC SQL and END-EXEC |

`run` and compiled programs share the code.

## Steps

1. The grammar leaves the last `;` before END-EXEC outside the statement.
2. A static text gets it back if the unit ends with `END`. A dynamic text is sent as it is, and a trigger in it has no bind variables.
3. Before a statement which commits, an open LOB is refused (13-7, 13-9).
4. The statement goes to the database. Its warning ORA-24344 becomes SQLWARN5, SQLWARN0 and SQLSTATE 01000, and SQLCODE stays 0, after a static CREATE of a procedure, function, package or package body. After any other statement it is the point USQ120.
5. A data definition statement ends the cursors which a commit ends, also when it fails.

## Decisions

- **A unit which does not compile is no error.** "The failure generates a warning, not an error" (Programmer's Guide 10.2, 6-16); SQLWARN5 is its flag (8-9), and Table 8-4 has 01000 for a warning.
- **SQLWARN5 is certain only where the guide has it**: a static CREATE of a procedure, function, package or package body (8-9). The database gives the same warning, ORA-24344, for a type, type body, trigger, `ALTER ... COMPILE`, `CREATE FORCE VIEW` and dynamic texts, but no page tells what the precompiler makes of it: the point USQ120. It is decided after the statement, as only its warning tells of the errors.
- **A private temporary table is known by its name.** DROP TABLE and TRUNCATE TABLE of one do not commit. Its prefix is a setting of the database; the default `ORA$PTT_` is taken, and with another prefix the statement counts as committing, which refuses more and executes nothing wrong.
- **A database through ODBC gets the text as it is.** The semicolon after `END` is measured for Oracle only (`bound_odbc`).
- **A dynamic text is not completed.** The guide has the program omit the statement terminator, but the semicolon after `END` is part of PL/SQL. Oracle gets what the program wrote, and tells by the warning when it is missing.
- **ALTER SESSION, ALTER SYSTEM and SET ROLE do not commit**: session and system control statements (SQL Language Reference 19, ch. 10).

## Refusals

- `:NEW` and `:OLD` in a static trigger: a name after a colon is a host variable, so it is "not defined", before the program runs.
- A statement which commits while a LOB is open.
- USQ120 at the default level: the program stops after the statement, which the database has executed and committed.
- `sqlwarn = [5]` in an answer for OpenESQL: its SQLWARN5 is reserved (iaf1742952518103).

## Known limits

- The interpreter of PL/SQL gives an error for a unit of its own which does not compile, not the warning: not yet.
