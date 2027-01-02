# EXEC SQL at run time: Pro*COBOL

## Purpose and limits

What a statement of EXEC SQL does when it runs: who answers it, the connection and its transaction, cursors and prepared statements, and what the program sees of the end in the SQLCA.

- The Pro*COBOL Programmer's Guides 8.0.3 to 23 and the Developer's Guide 26 are the specification, with the SQL Language Reference and the Database Error Messages. Oracle Database Free shows what the server does; it cannot show SQLLIB.
- The same code executes the embedded SQL of Db2 and of OpenESQL. OpenESQL through ODBC has its own path (`to_odbc.rs`, `odbc.rs`) and is not described here.
- How a host variable is sent and received is not here yet. Blocks of PL/SQL by our interpreter: [plsql-interpreter.md](plsql-interpreter.md).
- Users read [EXEC SQL](../docs/using/input/sql.md) and [databases](../docs/using/input/databases.md).
- Cases: [cases/procobol-runtime.tsv](cases/procobol-runtime.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-ir/src/sql.rs` | A statement lowered to `Sql`: `SqlAction`, host variables (`uses`, `into`), AT, FOR, the options of the precompiler (`OracleOptions`), and what the program looks at of the SQLCA (`AreasUse`) |
| `crates/cobaltite-description/src/sql.rs` | `execute`, `Executing`, `Session`: the order of steps, the state, answers, SQLCA, ORACA, descriptors |
| `…/sql/to_database.rs` | `from_database`: a statement for a `Database`, and its result as an `Answer` |
| `…/sql/database.rs` | The trait `Database`, `open`, `bound` (host variables to `:1`, `:2`), `session_nls`, `state_of_ora`, `Logged` |
| `…/sql/oracle.rs` | `Oracle`: the trait by ODPI-C, with the feature `oracle` |
| `…/sql/{lob,nls,datetime}.rs` | LOB statements, character sets, dates |
| `crates/cobaltite-interp/src/sql.rs`, `crates/cobaltite-native/src/sql.rs` | The storage of the program for `run` and for a compiled program, by the trait `Memory` |
| `crates/cobaltite-java/src/CobolSql.java`, `CobolDatabase.java` | The second implementation: rules, and the database by JDBC |

`run` and compiled programs share everything but `Memory`. Java repeats it. `crates/cobaltite-java/tests/sql.rs` runs the tests of the interpreter in both and compares output, end, texts and values; `NOT_YET` there lists what Java does not do.

## Data and states

### Who answers

`to_the_database` decides for each statement:

| `[database]` | A block, CALL, CREATE of a stored subprogram | Another statement |
| --- | --- | --- |
| none | answers | answers |
| no `connect` | answers, or the interpreter with `plsql = "interpreter"` | answers |
| `connect` | the database, the interpreter, or answers with `plsql = "mock"` | the database |

A result of a database is made into an `Answer`, so everything after that is one path.

### `Session`

One for the run. By the source and the name, as all programs of a source share them:

- `prepared`: the text of a prepared statement; `prepared_at`: its database; `freed`: RELEASE took it.
- `open`: the open cursors (`Open`), with their database, WITH HOLD, FOR UPDATE and `ended_by`; `closed`: those which CLOSE closed.
- `current_rows`: the ROWID of the last row which the latest FETCH of a cursor returned, for CURRENT OF; none after a FETCH of no row.

And by handle: cursor variables, locators, ROWIDs, runtime contexts. CONTEXT USE exchanges the statements, cursors and descriptors of the session with those of the context (`swap_context`).

What belongs to a session of the database is kept by the context and the name of AT (`Executing::file_session`): the number of transactions which have ended, the locks, and, for a LOB of the answers, the session in which it was got (`Origin::Table`), opened (`Lob::opened_in`) or written without FLUSH (`Locator::written_in`). COMMIT, ROLLBACK and a data definition statement look only at the LOBs of their own session (PCR-110), as each context has its own connections (10.2, 12-6, 12-7).

A locator remembers the session of the statement which gave it its LOB or file (`Locator::of`), with the answers and with a database. A statement of another session which reads it is refused before it runs (`Executing::locator_of_session`; PCR-111, PST-331): 13-3 does not let a locator be used in another session, and 13-7 has no distributed LOBs. A locator which only ALLOCATE made is of no session, as no page ties it to one.

### A cursor

| State | Set by | OPEN | FETCH | CLOSE |
| --- | --- | --- | --- | --- |
| Not known | start, or an OPEN that failed, also of an open cursor | opens | `USQ077` | `USQ077`, refused with MODE=ANSI |
| Open | OPEN | opens again with MODE=ORACLE, else SQL-02117 | the next row | closes |
| Open, its statement prepared again | PREPARE | opens again | refused, and CURRENT OF too | closes |
| Closed | CLOSE | opens | `USQ077` | 0, or SQL-02114 with MODE=ANSI, ANSI14 |
| Ended by COMMIT or ROLLBACK | `closes_cursors`, by FOR UPDATE, WITH HOLD, CLOSE_ON_COMMIT, CWH_SQL99 | opens | `USQ077`; for FOR UPDATE the database is asked, ORA-01002 (3-16) | as closed |
| Ended, but the pages disagree (`unsettled`) | COMMIT with MODE=ANSI14 | `USQ080` | `USQ080` | `USQ080` |
| May be ended | REQUEST BEGIN, REQUEST END | refused unless MODE=ORACLE | only an answer or the database says it | the same |
| Freed | RELEASE | opens | refused | refused |

### A connection

CONNECT opens it, by the name of AT and the runtime context, and sets language and territory of the session from NLS_LANG of the description. COMMIT or ROLLBACK ... RELEASE ends it: until CONNECT every statement that needs a session is `USQ067`. Each connection has its own transaction. The connection is made in the character set of NLS_LANG, or in UTF-8 beside the interpreter.

## Steps

`Executing::sql`, in this order. Until step 7 nothing has been sent, so a refusal there leaves the database as it was.

1. What needs no database (descriptors of ANSI dynamic SQL, ALLOCATE, FREE, contexts) is done and the statement ends. LOB statements go to `lob.rs`.
2. The text of PREPARE and EXECUTE IMMEDIATE is read from its host variable; EXECUTE and OPEN find the prepared one.
3. The host variables are read. An undefined byte in an input ends the run.
4. The database of AT is taken; for FETCH and CLOSE it is that of the OPEN.
5. RELEASE before (`logged_off`), freed cursors and statements (`not_freed`), closed cursors (`not_closed`): each refuses or ends the statement here.
6. A text known in part ends the statement: what it does is not known, and the run goes on until something looks at the result. Texts that the set of NLS_LANG cannot send as they are, are refused.
7. `answered`: the next answer that fits, or `from_database`.
8. The rows go into the host variables, a descriptor or the buffers of an SQLDA. A NULL without an indicator makes the statement ORA-01405.
9. `tell` fills the SQLCA; then the condition of WHENEVER is set (`outcome`), and PREPARE keeps its text if it ended well.
10. COMMIT, ROLLBACK and a definition statement end the transaction: `closes_cursors`, locators of tables. RELEASE frees the rest.

When the statement ends with an error, no host variable gets a value and the SQLCA has the error. The exception is a FETCH or SELECT INTO of host tables which the database stops at a row: the rows before it go into the tables (`stopped_at`; Programmer's Guide 10.2, 7-6). A cursor stays as it was; only a definition statement ends the transaction then too, as it commits before it runs.

### At the database

- `bound` gives the text its bind variables and takes INTO out of a query. A block, and CREATE PACKAGE, get their last `;` back, which the grammar leaves outside the statement.
- SELECT INTO is a cursor of which one row more than wanted is fetched.
- A cursor is opened without a row; each FETCH asks for its own, so an error comes with its row. `Database::fetch_until_error` gives the rows before it, and SQLERRD(3) counts them.
- DML with host tables is executed once for all rows; an error leaves the rows before it, and SQLERRD(3) counts them.
- A query of a cursor with CURRENT OF gets FOR UPDATE and a hidden ROWID behind its columns. `take_rowids` takes it from every row of a FETCH, also of one which an error stopped, before the rows become an `Answer`, and keeps that of the last (7-13).

## Decisions

| Decision | Reason |
| --- | --- |
| A result of the database becomes an `Answer` | One path for host variables and SQLCA, tested without a database |
| What is not known is marked, and ends the run where it is looked at | Most programs copy or pass the SQLCA without looking at the field; refusing at once would stop them |
| A compiled program marks the fields of the SQLCA and the ORACA, the host variables of a block, and those which get a NULL with UNSAFE_NULL=YES, as `run`; the rest of a VARRAW, which would not be known, stops it at the statement | A program which handles an error must run, and a copy must not have an old value without a word; following a VARRAW too would put the checks into nearly each program with SQL |
| No statement cache in ODPI-C | A text prepared once with and once without locators would get the statement of the other (ORA-03106, measured) |
| Language and territory come from the description, not from this machine | OCI and the JVM would each take them from their own environment |
| The bytes of a text are sent, not its characters | Pro*COBOL sends the bytes of the item in the set of NLS_LANG (12.2, 4-33) |
| FETCH of a closed cursor is refused by default | No page says what SQLLIB gives, and it cannot be measured |
| The end of the run does nothing to an open transaction | The connection is dropped, and Oracle rolls back what was not committed; the Developer's Guide 26 calls that an abnormal end |

## Refusals

- Before the run: names WHENEVER does not find, two ATs in CONNECT, reserved fields of SQLERRD (`USQ057`), options which are not supported.
- Before the statement is sent: `USQ067`, `USQ077`, `USQ080`, everything `from_database` answers with "not supported with a database yet".
- After it: `USQ118` and `USQ119` (SQLERRD(3) after a failure, and after CALL, CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN, whose rows no guide counts), `USQ035` (SQLERRD(3) after SQL-02112), `USQ076` (SQLERRD(5)), `USQ051`, `USQ056`, `USQ068`, `USQ096` (what a block gave). The change in the database is done then; the program does not go on, so it is not committed.
- The points are in [unspecified behaviour](../docs/unspecified-behaviour.md#points-of-exec-sql).

## Known limits

- A static CREATE PROCEDURE or CREATE FUNCTION loses its last `;` at a database and is made invalid: a row of state `defect`.
- A value of the database that is too long is refused with a message about the description of the input: a row of state `defect`.
- ALTER SESSION and ALTER SYSTEM count as definition statements (`DEFINITIONS`) and end cursors, though they do not commit: a row of state `defect`.
- With a database SQLERRD(3) is not known after CREATE TABLE ... AS SELECT: the README of 10.1 and 11.1 says that the rows count (bug 414298), and the library does not tell them. The README tells it of EXECUTE IMMEDIATE; the static statement is taken as the same.
- Accepted, `USQ118` and `USQ119` warn at each such statement of a program which looks at SQLERRD(3) anywhere (`rows_at`), also if the run does not come to the look: the check is one of the program, not of the run.
- SQLERRD(3) after statements of SQLLIB alone keeps its value: a row of state `unsettled`.
- Java: OpenESQL through ODBC, GEN-SQLCA, INIT and the interpreter of PL/SQL are not yet there.
- Not yet with a database: a block given an open cursor variable, tables of dates or locators in a block, descriptors with a block.

## To change something

- A rule of `sql.rs` or `to_database.rs` is there a second time in `CobolSql.java` or `CobolDatabase.java`. A test in `crates/cobaltite-interp/tests/sql/cases.rs` runs in both.
- A program in `apps/cobaltite-cli/tests/oracle` runs at a database, with its answers, compiled and in Java, and must do the same everywhere. `oracle-refused` has those which are refused. They are ignored without a database.
- `COBALTITE_DATABASE_LOG` writes what goes to the database; the test in Java compares both logs.
