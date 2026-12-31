# The interpreter of PL/SQL beside a database

## Purpose and limits

What the interpreter (`plsql = "interpreter"`) keeps in step with the database of `connect`: the transaction, the units of the program and the formats of the session. A block must leave the same data and give the same values as with `plsql = "database"`. It is for Pro\*COBOL. Java has no interpreter of PL/SQL.

- Cases: [cases/plsql-interpreter-database.tsv](cases/plsql-interpreter-database.tsv).
- Users read [the guide](../docs/using/input/interpreters.md); measurements are in the evidence: [transactions](../docs/evidence/plsql.md#plsql-transactions), [territories](../docs/evidence/plsql.md#plsql-territories).
- Binds of a block: [plsql-binds.md](plsql-binds.md).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-plsql/src/lib.rs` | The trait `Sql`, what the interpreter asks of the database: `begin_block`, `end_block`, `formats`, `knows`, `owns` |
| `crates/cobaltite-plsql/src/run.rs` | `one_statement` (a block for the database), `create`, `drop_object`, `uncompiled` (names which are there but cannot be used) |
| `crates/cobaltite-plsql/src/stored.rs` | `Stored`: the units of a session, valid and invalid |
| `crates/cobaltite-plsql/src/packages.rs` | `Session::known`: formats and time zones, read once |
| `crates/cobaltite-plsql/src/convert.rs` | `SessionFormats`, `Nls`: what conversions without a format go by |
| `crates/cobaltite-description/src/sql/interpreted.rs` | `Inner`: the savepoints; `run_unnoted`: the commits of CREATE and DROP, the warning of a unit with errors |

`run` and compiled programs share the code.

## Data and states

- **Savepoints** (`Inner::marks`): the savepoints set since the block began, in their order, those of the interpreter (`Block`) and of the block (`Named`). COMMIT, ROLLBACK and data definition empty the list; `ROLLBACK TO` cuts it after the name, or empties it for a savepoint of the program.
- **Units** (`Stored`): of a connection. A name has one procedure, function or package. An invalid unit has its name and kind only.
- **Session** (`Session`): formats and time zones, read by the first block which needs them, and forgotten after ALTER SESSION, after EXECUTE IMMEDIATE of ALTER SESSION or CALL, and with the connection. Without a database an ALTER SESSION which an answer took makes them unknown (`Session::unsettled`, from `Database::session_changed`).
- **Columns with a time zone** (`Inner::zoned`): of each open query, which columns come as text in a format of the session (`BindKind::Zoned`).

## Steps

1. A block begins: the formats of the session are set for the conversions; the time zones if its text or a unit has a word of them.
2. Before the first statement which may change something, each running block without a savepoint gets one, the outer first. A query gets none unless it has FOR UPDATE.
3. The block fails or is refused: `ROLLBACK TO` its savepoint. The savepoints which the block itself set are set again at that place, as the database still has them. Where the savepoint is gone, as a procedure of the database committed, the block is refused with both errors.
4. The rows of a query of a block: `Database::open_of_block` gives DATE and TIMESTAMP columns as they are (`Cell::Datetime`), all others as for a program. RETURNING into a DATE is bound as a DATE. A column with a time zone is marked, and `column_value` refuses it for a DATE or TIMESTAMP variable where the format leaves out a part of the value.
5. CREATE of a name which the session does not have: the database is asked for an object of that name in the schema (`Sql::owns`).
6. CREATE and DROP of a unit: done in the session, then COMMIT in the database, also after an error, but not after a refusal or ORA-04050.

## Decisions

| Decision | Reason |
| --- | --- |
| A savepoint before the first change, not at the start of the block | A block without changes costs no round trip |
| After a data definition, COMMIT or ROLLBACK which failed in a block, the database is asked whether a transaction is open | A definition which the database could not parse commits nothing, any other has committed; a COMMIT which fails by a deferred constraint has rolled back |
| An error of that question is not told | The error of the statement is the one of the program; a savepoint which is gone tells itself at `ROLLBACK TO` |
| The formats come from NLS_SESSION_PARAMETERS, not from NLS_LANG | ALTER SESSION, also in a block, and a logon trigger change them |
| Without a database each setting of the territory has a `Basis`: told by a manual, measured (`UPL004`) or not known | Manuals give some values in examples; no manual lists them all |
| A `Basis::Measured` is noted where a conversion uses it (`measured_taken`), not where the block begins | A block without such a conversion has no warning |
| A year needs SYYYY to be whole | YYYY writes the same for a year and the one as many years before Christ |
| A CALL which NO_DATA_FOUND ends is the point `UPL003` (`Options::call_not_found`) | No manual tells what it gives |
| A host variable in USING IN OUT is the point `UPL005` (`Options::using_in_out`), and so is a bind variable there in a block of EXECUTE IMMEDIATE, which runs with the same option. At `measured` the machine notes which bind variables a statement has given a value (`given_binds`, set by `variable_mut`, not by USING IN OUT), and leaves the others as they were | The database does not do what the page says, in both blocks alike; it goes by the statements which ran, not by the text of the block |
| ORA-00955 for a name of the schema, but no OR REPLACE of its unit | The interpreter keeps its units out of the database, so that the old one would stay there for all others |
| `owns` asks ALL_OBJECTS in the namespace 1 of the current schema, not DBMS_SQL.PARSE | A public synonym or a unit of another schema does not take the name |
| A column with a time zone is refused, not guessed, where its text is not whole | The driver gives the offset and not the name of the time zone, and the text by default no century; only of the time of now it is known, so not in a query with a set operator |
| DATE and TIMESTAMP columns do not come as text | The formats of the session may lack the time and the century |
| A unit of the database is asked for with DBMS_SQL.PARSE | It tells PLS-00201 only for a name which is nowhere or which the user may not use |

## Refusals

| What | Where |
| --- | --- |
| A name which only the database has, in a block, CALL, CREATE or DROP | `uncompiled`, `create`, `run_unnoted` |
| A CALL which NO_DATA_FOUND ends (`UPL003`) | `one_statement` |
| A host variable, or a bind variable of a block of EXECUTE IMMEDIATE, in USING IN OUT (`UPL005`) | `check_using`, before the block with it runs |
| A column with a time zone, and RETURNING INTO a TIMESTAMP, whose text would not be whole | `column_value`, `returned_whole` |
| A setting of the session which the program changes without a database | `Session::unsettled` at the conversion, `execute_immediate` |
| A package whose body is missing or invalid | `uncompiled` |
| An invalid unit in a block without a user name (no `connect` and no `[database.session]`) | `uncompiled` |
| CREATE with IF NOT EXISTS | `create` |
| A calendar other than GREGORIAN, a linguistic comparison, a territory which was not measured | `SessionFormats`, before the block or at the conversion |
| A setting of a territory which no manual gives, without a database (`UPL004`) | `Basis::used`, at the conversion |
| A year before 1, and SYYYY with FX in TO_DATE | `parse_datetime_zone` |
| Names of months and days, AM and AD in another date language | `Nls::american` |
| CHAR or VARCHAR2 in the text with NLS_LENGTH_SEMANTICS = CHAR | `Session::known` |

## Known limits

- A column with a time zone goes into a DATE or TIMESTAMP variable only with a format of the session which has all its parts. Not yet with others, as the driver gives the offset and not the name of the time zone.
- After a CONNECT without a database the settings which an ALTER SESSION before it changed stay unknown.
- ORA-06512 has the line, but not the name of a unit of the program.
- Inside a block, EXECUTE IMMEDIATE of a CALL of a unit of the program is refused; the program's own EXECUTE IMMEDIATE of it runs the CALL.
- A package without a body is refused also where it has no subprogram.
- Messages of errors are in English, whatever NLS_LANGUAGE is: not yet.
- A unit made by EXECUTE IMMEDIATE in a block is made in the database, so that the interpreter refuses its use.
- The units are those of the connection, not of the database: another connection does not see them.
