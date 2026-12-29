# DESCRIBE CURSOR of OpenESQL

Cases: [cases/openesql-describe-cursor.tsv](cases/openesql-describe-cursor.tsv), `ODC-`. What a user sees: [openesql.md](../docs/using/input/openesql.md).

## Purpose and limits

`EXEC SQL DESCRIBE CURSOR cursor_name INTO :sqlda END-EXEC` puts the columns of the result set of an open cursor into an SQLDA (elf1742952514882, format 2 of DESCRIBE). It is of OpenESQL only. It runs with the answers of a description (run, compiled, Java) and with a database through ODBC (run). Compiled programs have no driver for ODBC and Java refuses the ODBC kinds, as for every other statement.

Not in here: `DESCRIBE` of a prepared statement and `PREPARE INTO`, whose results stay as they are, and `DESCRIBE CURSOR` of Db2, which stays refused with "is of OpenESQL".

## What the pages say

| Page | What it settles |
| --- | --- |
| elf1742952514882 (ED 12.0 en) | The operand is "the name of an open cursor"; the statement "describes the result set for an open cursor"; the colon of the SQLDA is optional; with SQLN 0 no entries are made and SQLD gets the number required |
| BKDBDBDATAS022 (VC 11.0 ja) | What DESCRIBE returns depends on the data source; SQLLEN of NUMERIC and DECIMAL has the precision and the scale of the result |
| HRDBRHESQL18 (VC 11.0 ja) | The items of the SQLDA and the values of SQLTYPE |
| hqm1742952528237 (vcedmessages 12.0 en) | -19701 without a connection |
| pih1742952490398 (ED 12.0 en) | ANSI92ENTRY gives an SQLSTATE for `FETCH` of a cursor which is not open; it names no `DESCRIBE` |

No page says what a cursor which is not open gives, nor what the statement gives when the cursor has no result set left.

## Parts

One question, "is this a statement at its open cursor, which has no `AT` and goes to the connection of the cursor", is asked in several places, each with a list of its own. `SqlAction::at_its_cursor()` becomes the one place: true for `Fetch`, `Close`, `NextResultSet` and `DescribeCursor`. `SqlAction::cursor()` stays the one place for "which cursor".

| Place | Change |
| --- | --- |
| `crates/cobaltite-runtime/src/sql.rs` | New `SqlAction::DescribeCursor { cursor: usize }`: in the enum, in `map` (copied as it is) and in `cursor()`. New `at_its_cursor()` |
| `crates/cobaltite-interp/src/sql.rs`, the `match` which finds the cursor of a statement | Its copy of `SqlAction::cursor()` goes; it calls that |
| `crates/cobaltite-ir/src/sql.rs`, `refused_in_open_esql` | The line of `describeStatement` with `cursorName` goes |
| the same, `"describeStatement"` where the action is made | See step 1 |
| the same, `statement_at` | Refuses `AT`, see "Refusals" |
| `crates/cobaltite-description/src/sql.rs`: `Open` | New `query: Option<String>`, see "Data" |
| the same: the `match` which makes `other`; `session_at`; `what`; `answered` | See "Steps" |
| `crates/cobaltite-description/src/sql/connections.rs`: the three lists of cursor statements | `at_its_cursor()`, with `Open` beside it in `by_its_connection` and `without_an_answer`, and `FetchVariable` and `CloseVariable` beside it in the first one, as now |
| `crates/cobaltite-description/src/sql/to_odbc.rs`, `odbc_answer` | `at_its_cursor()` decides at the gate of the current connection and for `key`; `DescribeCursor` gets an arm of its own; `sqlda_columns` in two parts |
| `crates/cobaltite-description/src/sql/odbc.rs`, `odbc/driver.rs` | `Odbc::described_cursor`; the pure function `numeric_precision`; the first sizes of the columns in `Cursor`, see "The precision of a NUMERIC" |
| `crates/cobaltite-java/src/CobolSql.java` | `Action.atItsCursor()`; `Open.query`; the same steps with answers. The JSON of the action is read as it is: its kind is `DescribeCursor` and its `cursor` is read already |

`crates/cobaltite-llvm` needs no change: the action is data there. check, lint and the graph need none either: they take the SQLDA by the same clause as for `DESCRIBE S1`.

## Data

`Sql::describes` has the SQLDA, made by `descriptor` as for `DESCRIBE S1`.

`Open::query` is the text by which the answer of `OPEN` was found, for OpenESQL only:

- It is `other` of `OPEN`, so the text of the DECLARE for a static cursor and the prepared text at the time of `OPEN` for a prepared one. A later `PREPARE` of the same name does not change it.
- If the cursor is declared `AT` a database, `self.at` has the words of `AT`, and they stand before the text with a space: `AT DB1 SELECT A FROM T`. So the answer with columns is written as the one of `OPEN` is.
- `GET NEXT RESULT SET` which ends with an SQLCODE of 0 or more, 100 included, sets it to `None`: the columns of that text are those of the first result set only.
- It is `None` for a cursor variable and for Pro\*COBOL. `CLOSE` drops it with the `Open`, and another `OPEN` makes it anew.

## Steps

### Lowering, before anything runs

1. In `"describeStatement"`, if the statement has `cursorName`: without `describes` (no SQLDA) it is `unsupported`, as now for `DESCRIBE S1`; else the action is `DescribeCursor { cursor: self.cursor(&s)? }`. `cursor` compares the names by CURSORCASE and refuses one without a DECLARE. This branch is before `statementName` is asked for.
2. `statement_at` refuses `AT`.
3. The SQLDA is checked by `descriptor`, with its messages: not defined, not an SQLDA, without storage of its own.

### With the answers of a description

1. `other` is `Open::query` if the cursor is open for certain, that is, `ended_by` is `None`; else `None`. `values` stays empty.
2. `session_at` is `cursor_database()`, by `at_its_cursor()`. `what` is the words of the statement itself, as for `Describe`, and not of the query.
3. `answered` looks for the answer as for `DESCRIBE S1`: one with `columns` for `other`, or one for the text of the statement itself, `DESCRIBE CURSOR C1 INTO :SQLDA`, which can have `columns` or an `sqlcode`. The second fits in every state of the cursor, as the own answer of a `FETCH` does.
4. Without an answer which tells an SQLCODE, `by_its_connection` gives -19701 when no connection is left.
5. Still without an answer, the run ends with an error. If the cursor is not open for certain it is that of "Refusals"; else it is the one of `find_answer`. `other-sql` never answers it, as it has no columns.
6. `describe` fills the SQLDA, as for `DESCRIBE S1`.

An answer with columns is used once, or always with `repeat = true`. A program which has `DESCRIBE S1` and `DESCRIBE CURSOR C1` for the same text needs two of them, or `repeat`.

### Through ODBC

1. -19701 without any connection, as for every statement. The gate of the current connection, USQ130, does not hold for a statement `at_its_cursor()`: `DESCRIBE CURSOR`, `FETCH`, `CLOSE` and `GET NEXT RESULT SET` go to the connection of their cursor, as with answers. Every other statement still stops there.
2. The cursor has to be open: `session.open` has it and `ended_by` is `None`, as `FETCH` asks. Else it is refused. `ended_by` has to be right for this: a `COMMIT` or `ROLLBACK` at one connection must not mark the cursors of another (ODC-074). `closes_cursors` goes by the current connection of the session, which has to follow `CONNECT`, `SET CONNECTION` and the end of a connection through ODBC too; that has to hold before this statement is coded.
3. `Odbc::described_cursor(cursor)` asks the handle of the cursor. It gives one of three results:
   - `NoResultSet` if `at_end` is set or `kinds` is empty;
   - `RowOfCall` if `own` is set;
   - `Columns` else: for each column 1 to `kinds.len()` the `Described` of SQLDescribeCol and its `Precision` (below). The loop of `described` becomes a function of the handle and the number of columns, which both call.
4. `sqlda_columns` is cut in two. The first part gets the `Described` of a statement or its parameters, and turns the errors of the driver into messages. The second makes the `Column`s from them, with USQ075, USQ074 and what is not done yet, for all three: statement, parameters, cursor. `DescribeCursor` turns the errors of the driver into the same messages.
5. For a cursor, the second part adds each column whose `Precision` is `None` or `NotKnown` to the open points of USQ074.
6. The answer has the columns and no rows, with SQLCODE 0, as that of `DESCRIBE S1`. `describe` fills the SQLDA.

The SQLDA is not touched before step 6, so a refusal leaves it as it was. No text of the program goes to the database. The cursor is not moved: the next `FETCH` gives the row it would have given.

### The precision of a NUMERIC, PostgreSQL only

psqlODBC tells a declared precision from none only by the attribute `SQL_ATTR_PGOPT_UNKNOWNSIZES` (65542) of the connection: at 1 a column without a precision has the size 0, and a declared one keeps its own. It also keeps the description of a column of a table from the first SQLDescribeCol which asks for the type or for nullability, and gives that afterwards whatever the attribute is. So the question has to come first, and must not ask for either.

`Driver::first_sizes(statement, connection) -> FirstSizes` runs with `kind = "postgresql"` right after the statement is executed, before any other SQLDescribeCol of the result set: in `opened` before `kinds_of`, in `at_result_set` before each `kinds_of` (so for a call and for `next_results`). In this order:

1. SQLGetConnectAttr of 65542 and of 65538 (`SQL_ATTR_PGOPT_PARSE`), each an `i32`.
2. SQLSetConnectAttr of 65542 to 1, the integer passed as the pointer, with the length SQL_IS_INTEGER (-6).
3. SQLDescribeCol for each column of SQLNumResultCols, with a buffer for the size only: null pointers for the name, the type, the digits and nullability.
4. SQLSetConnectAttr of 65542 to the value of step 1, also after an error in step 3, that of SQLNumResultCols included.

Steps 2 to 4 are one function without an early return (no `?` and no `return` between set and restore): it keeps the result of step 3, restores, and only then looks at the result.

`FirstSizes { sizes: Option<Vec<usize>>, unknown_sizes: Option<i32>, parses: bool }` is kept in `Cursor`, anew for each result set. An error in step 1, 2 or 3 makes `sizes` `None`, and is no error of `OPEN`. An error in step 4 is one of `OPEN`, as the connection would go on with another setting. `parses` is true if 65538 is not 0 or cannot be read, or if the cursor was opened with a concurrency (`Opening::concurrency`): the driver may then have described the columns itself before step 3. Nothing goes to the server.

`numeric_precision(sql_type, now, first, unknown_sizes, parses) -> Precision` is asked at `DESCRIBE CURSOR`, for the SQL types 2 and 3; any other type, and any other server, is `Declared`. `now` is the size of SQLDescribeCol at that moment, `first` the one kept. The first line that fits:

| `first` | Result |
| --- | --- |
| 0 | `None` |
| 28, and `parses` | `NotKnown` |
| any other | `Declared` |
| not there, `unknown_sizes` is not 0 or not there | `NotKnown` |
| not there, `now` is 0 or at least 28 | `NotKnown` |
| not there, any other `now` | `Declared` |

### First step of the coder: a trial

The table above rests on reading the source of psqlODBC. Before anything else a test with the feature `odbc`, run by `tools/odbc-test.sh` and not committed, prints the size and the digits of `first_sizes` and then of the usual SQLDescribeCol, for the columns X NUMERIC, X + 0, D NUMERIC(7,2), E NUMERIC(28,2), F NUMERIC(40,2) and SUM(D):

- at `OPEN`, after the first and the second `FETCH`, and after 100;
- with the connection string as it is, and with each of `UseDeclareFetch=1;Fetch=1`, `UnknownSizes=1`, `UnknownSizes=2` and `Parse=1` added;
- for a cursor with a concurrency, and for the second of two result sets;
- with `DESCRIBE S1` of X on the same connection afterwards, which has to give what it gives without the trial (28 and 6 with the string as it is).

Expected: the first sizes are 0, 0, 7, 28, 40 and 0, in every case but those of `parses`, where X may be 28. The usual SQLDescribeCol gives 28 and 6 for X at every moment with the string as it is, and for X + 0 digits which follow the rows read.

If a declared column and one without a precision cannot be told apart so, or the attribute cannot be set or restored through the driver manager, the fallback is the last three lines of the table alone: `first_sizes` only reads 65542, and `sizes` is always `None`. A declared NUMERIC of 28 or more digits is then refused with those without a precision, ODC-053 and ODC-068 expect that, and the guide says it. Neither way lets a column without a precision through without the point.

## Decisions

- **The handle of the cursor, not the prepared statement.** A program can prepare the same name again after `OPEN`, and `FETCH` still gives the rows of the old text. The handle also has the columns after `GET NEXT RESULT SET`, and works when another connection is the current one.
- **At any time while the cursor is open**: before the first `FETCH`, after one, and after the `FETCH` which gave 100. ODBC allows SQLDescribeCol in all of them, and the page asks only for an open cursor.
- **A cursor which is not open is refused, with ANSI92ENTRY too.** The page asks for an open cursor, and the page of ANSI92ENTRY is about `FETCH`.
- **A NUMERIC without a declared precision of PostgreSQL is part of USQ074, for `DESCRIBE CURSOR` only.** The page wants the precision and the scale of the result. The driver gives neither for such a column: for one of a table its default, 28 and 6, at every moment; for an expression, or with `UnknownSizes=2`, what the rows read so far have, so that two `DESCRIBE CURSOR` of one cursor can differ.
  - A declared precision is certain, however large, so such a column is described, whatever `UnknownSizes` the connection string has. Above 255 it stays refused, as for `DESCRIBE S1`: it does not go into a byte.
  - Refused by default. At `unguaranteed` the program gets what the driver gives at that moment, with the notice of the point.
  - Ruled out: to prepare the text again and compare, as it sends another statement within the transaction of the program; and to take the values of `DESCRIBE S1`, which are a default of the driver (28 and 6) and not of the result.
- **The connection of the cursor decides, not the current one.** The statement has no `AT`, and its cursor is open at one connection. That another connection ended says nothing about it, so there is nothing which USQ130 would leave open. `FETCH`, `CLOSE` and `GET NEXT RESULT SET` go through the same gate and get the same answer.
- **With AUTOCOMMIT it is refused through ODBC**, as `FETCH` is: the commit after `OPEN` may have closed the cursor, and no page says whether it does.
- **An action of its own, not a field of `Describe`.** All that `Describe` does goes by the name of a prepared statement: its connection, USQ131, whether it is parsed. None of it holds for a cursor.
- **The answer with columns is found by the text of the query**, as for `DESCRIBE S1`, so that one description serves both.

## Refusals

Before the program runs:

| What | Words |
| --- | --- |
| No DECLARE | `there is no DECLARE for the cursor C1 in this source` |
| `AT` | `DESCRIBE CURSOR has no AT in its syntax (elf1742952514882): the cursor is at the database of its DECLARE` |
| Not OpenESQL | as now: the statement `is of OpenESQL` |
| The SQLDA | as for `DESCRIBE S1`: `NODA is not defined`; `not supported: OTHER, as it has no SQLNAME, so it is not an SQLDA of Db2`; `not supported: :SQLDA, as it does not have storage of its own, nor is it a parameter` |

When it runs, with the SQLDA and the SQLCA untouched. `{text}` is the short text of the statement:

| What | Words |
| --- | --- |
| Never opened, or closed by `CLOSE` | `not supported: DESCRIBE CURSOR of the cursor C1, which is not open, as the page describes the result set of an open cursor and gives no SQLCODE for another (elf1742952514882): {text}` |
| `ended_by` is set and `closed` | the same with `which COMMIT closed` for `which is not open`, and the statement which closed it |
| `ended_by` is set and not `closed` | the same with `which COMMIT may have closed`; with AUTOCOMMIT `which the commit of autocommit mode may have closed` |
| These three with answers | behind it: `; the description of the input needs an answer for {text}` |
| No result set, ODBC | `not supported: DESCRIBE CURSOR of the cursor C1, which has no result set, as the page describes the result set of an open cursor (elf1742952514882): {text}` |
| The row of a call at PostgreSQL, ODBC | `not supported with a database through ODBC yet: DESCRIBE CURSOR of the cursor C1 of a stored procedure whose OUT parameters PostgreSQL gives as its row: {text}` |
| A NUMERIC without a precision, ODBC | in the list of USQ074: `the precision and the scale of the NUMERIC column X, which has none declared, as the driver gives its default or that of the rows read so far and SQLLEN has those of the result (BKDBDBDATAS022); a CAST in the query to a NUMERIC with a precision and a scale which hold its values settles it` |
| The same, `NotKnown` | the same with `of which the driver does not tell whether they are declared` for `which has none declared`, and at the end `a CAST in the query to a NUMERIC with a precision below 28, without UnknownSizes in the connection string, settles it` |

One function makes the first four, for both ways; Java has the same.

## What changes for programs

- Programs with `DESCRIBE CURSOR`, which are refused today before they run: they run, or end with an error at the statement.
- Programs through ODBC which stop today with USQ130 at a `FETCH`, `CLOSE` or `GET NEXT RESULT SET`, after the current connection ended while the one of the cursor is still open: the statement runs. If the cursor was at the connection which ended, they stop with the words for a cursor which is not open, or with ANSI92ENTRY `FETCH` gives -19519 and 24000.

No program which runs today stops or gives another result.

## Tests

- With answers: `crates/cobaltite-interp/tests/sql/cases.rs`, by the model of `describe_select_list_and_bind_variables_hrdbrhesql0c`; the same programs in Java; one program `sql-describe-cursor-mf` in `apps/cobaltite-cli/tests/compile`, which runs compiled.
- `what_open_esql_still_refuses` loses its line of `DESCRIBE CURSOR`. `what_is_only_of_open_esql_is_refused` stays.
- `numeric_precision` has a unit test in `odbc.rs`, without a database.
- `connect_through_odbc_bcj1764777205979` keeps its USQ130 of `DELETE` and `CONNECT RESET`.
- The rows with "PostgreSQL:" in front need a real PostgreSQL, by the model of `describe_through_odbc_hrdbrhesql0c`, run by `tools/odbc-test.sh`; without one they say that they were skipped. The trial of ODC-050 and ODC-051 uses the table `T (K INTEGER NOT NULL, C CHAR(5), D NUMERIC(7,2), X NUMERIC)` with the rows `(1, 'a', 1.25, 5)` and `(2, 'b', 2.5, 1.125)`.

The values for X and X + 0 at `unguaranteed` (ODC-051) are confirmed by the trial; the row gets what it printed if that differs.

## Docs which change with the code

In English, Chinese and Japanese: `docs/using/input/openesql.md` (the two places which say that it is refused; the answer with columns; the NUMERIC and its CAST, with the reason that the driver gives its default or that of the rows read so far; that through ODBC with AUTOCOMMIT every `DESCRIBE CURSOR` is refused, and what to do: `NOAUTOCOMMIT`; and where it says that a statement is refused after `RESET` of the current connection, that `FETCH`, `CLOSE`, `GET NEXT RESULT SET` and `DESCRIBE CURSOR` of a cursor at another connection run), `docs/dialects/compatibility-notes/procobol.md` (the list of what is refused of OpenESQL), `docs/dialects/compatibility/README.md` (the row of OpenESQL). Also in the three languages `docs/unspecified-behaviour.md`: USQ074, and at USQ130 the same four statements. In English: the texts of USQ074 in `crates/cobaltite-rules/unspecified/sql.toml`, `Unspecified.java` and `docs/unspecified-inventory.tsv`; the search in `docs/evidence/sql.md` under USQ074, with the pages above and the source files `results.c` and `pgtypes.c` of psqlODBC (`getNumericColumnSizeX`, `getNumericDecimalDigitsX`). The form `openesql/HRDBRHESQL0Cb` leaves [its list](open-forms/openesql.txt).

## Known limits

- With `Parse=1` in the connection string, or a cursor with a concurrency, a `NUMERIC(28, s)` is refused with those of which the driver does not tell whether they are declared. Other precisions are described.
- Whether psqlODBC asks the server for the nullability of a column is up to the driver; it is a query on the same connection.
- The answers do not have the columns of the result sets after the first: `DESCRIBE CURSOR` after `GET NEXT RESULT SET` needs an answer of its own.
