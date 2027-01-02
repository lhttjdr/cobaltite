# SQL

English · [简体中文](../../zh/using/input/sql.md) · [日本語](../../ja/using/input/sql.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

Without `[database]` there is no database, and nothing here knows what a statement does: `EXEC SQL` gets what the
file has for its text; with it, an Oracle Database executes the statements of Pro\*COBOL, see
[A database for Pro\*COBOL](databases.md#a-database-for-procobol). Without a description, programs with it are not executed.

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` is compared word by word, without regard to upper and lower case, spaces and line
ends; `...` stands for any words. It can be the statement as it is in the program, such as
`OPEN C1` or `EXECUTE S1 ...`, or the one which that executes: the query of the cursor, or the
text given to `PREPARE` or `EXECUTE IMMEDIATE`. Each entry is for one execution, in the order of
the file, and with `repeat = true` for all from then on.

| Statement | What it needs |
| --- | --- |
| `SELECT ... INTO`, `VALUES ... INTO`, `SET :A = ...` | `rows` with one row, or with none for "not found" |
| `OPEN` | `rows`, which the `FETCH` statements get one after another |
| `FETCH`, `CLOSE` | nothing, if the cursor is open; but can have its own entry |
| `DESCRIBE`, `PREPARE ... INTO` | `columns`, see below |
| `CALL` with host variables | `sqlcode`, and `sets` with those which it changes: `sets = { WS-RATE = 1.08 }` |
| a prepared `CALL` of Pro*COBOL with host variables, a descriptor or an SQLDA in `USING` | the same as `CALL`: `statement = "CALL P(:A)"`, the text of `PREPARE`; for a descriptor or an SQLDA without `sets`. With a host table and no answer of its own it gets what `other-sql` says, and the table stays as it was: [a prepared CALL](databases.md#procobol-prepared-call) |
| `EXECUTE BEGIN ... END;` of Pro*COBOL, a block of PL/SQL | the same as `CALL`: `statement = "EXECUTE BEGIN ..."`; and `opens` with the rows of the cursor variables which it opens, see below |
| `CALL ... INTO` of Pro*COBOL | the same as `CALL`, and `rows` with one row for the value which is returned, or with none |
| `INSERT`, `UPDATE` or `DELETE` with `RETURNING ... INTO` of Pro*COBOL | the same as `SELECT ... INTO`: `rows` with one row, or with none for "not found" |
| Any other | `sqlcode`; if it has no entry, what `other-sql` says |

With Pro\*COBOL, after a `PREPARE` whose answer is an error, `EXECUTE`, `DESCRIBE` and `OPEN` of that statement are -1003, "no statement parsed", as [with a database](databases.md#prepare), and need no entry. With the other precompilers they are refused.

With `rows`, `sqlcode` is 0 if it is not there. A row has a value for each host variable, for a
structure one for each item in it. Tables get one row in each occurrence. `{ null = true }` needs an indicator, and leaves the variable as
it was. A host variable has [no subscript](openesql.md#host-variables-with-a-subscript). For the host tables of Pro*COBOL `rows` and a negative `sqlcode` are an error in a row: the rows before it are given, and `SQLERRD(3)` counts them (10.2, 7-6, 8-8). These can be there as well:

- `sqlstate`: without it `00000` or `02000` for 0 and "not found". For any other `SQLCODE` it is
  an error if it is not there, and one of the programs uses `SQLSTATE`. Any name of its storage counts: a
  condition (level 88) or an item under it, a group with it, and what redefines it. A program which only gives it a value, as with `INITIALIZE SQLCA`, or moves or passes the SQLCA as a whole, does not need it: see [The SQLCA as a whole](#the-sqlca-as-a-whole).
- `row-count`: for `SQLERRD(3)`, with the same rule, by any name of its storage, after `INSERT`, `UPDATE`, `DELETE` and `MERGE`.
- `rowid`: Pro*COBOL, the ROWID of the last row which the statement inserted, updated or selected, which `CALL "SQLROWIDGET"` gives (G 10.2, 4-27).
- `parse-offset`: Pro*COBOL, the offset of the parse error of a statement which failed, for `SQLERRD(5)`; the first character is 0 (G 19, 8.3.3.4, p. 8-7). It is an error if it is not there after an error and one of the programs looks at `SQLERRD(5)`, and with a statement which did not fail it can only be 0.
- `message`: for `SQLERRM`, which is empty without it.

An entry can be for certain values in the host variables which the statement uses, and for
`OPEN` also those in the query of the cursor. The others with the same text are for other values:

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

A name in `with` is written as in the statement; one of a table is `"NAMES(2)"`, one in a
structure `"REC.ID"`. It is an error if the statement does not use it.

In `OPEN ... USING`, the names in `with` are those of the host variables of the query of the cursor. A table
of `USING` gives a value for each of its elements, `NAME(1)` to `NAME(n)`: `n` is the number of `FOR :n OPEN`,
and without it all the elements of the smallest table. The answer can be written with or without the `FOR :n`.
A scalar is a table of one element, and the smallest table counts (G 7-10, 7-7): with a scalar in `USING` as
well only `NAME(1)` is given. With Pro*COBOL a query has no `FOR` in its `OPEN`
([groups and FOR](#procobol-groups-and-for)). The same holds for INSERT with tables and scalars in `VALUES`, which
Pro*COBOL executes for the first element of the tables with a warning (G 7-10); so does Cobaltite.

## Several rows, and not the next one

`FETCH` with `PRIOR`, `FIRST`, `LAST`, `CURRENT`, `BEFORE`, `AFTER`, `ABSOLUTE` and `RELATIVE` needs a
cursor with `SCROLL`. For Pro\*COBOL, with answers as with a database, a scrollable cursor follows OCI
(under "A database for Pro\*COBOL" below). For the others, where it is after a `FETCH` beyond the ends
is as in the SQL Reference of Db2. That tells two things about `NEXT` after the last row and `PRIOR`
before the first one, so a `FETCH` for which it matters needs its own entry then.

A `FETCH` of Pro\*COBOL without `INTO` or `USING` is refused before the program runs, whether the cursor has rows or not: "the INTO clause and
list of output host variables are part of the FETCH statement" (Pro\*COBOL Programmer's Guide 19c, 5-11, E-37). The message says "as it has no INTO or
USING, which tell where the row goes". A `--` before them on the same line, as in `FETCH C--R INTO :N`, makes them a comment: rename the cursor
(`two_hyphens_inside_the_name_of_a_cursor_2_2_6`).

| | Db2: `FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle and HiRDB: `FETCH C INTO ...` with tables |
| --- | --- | --- |
| Rows | as `FOR` says, or else as many as the last rowset | as many as the shortest table has, or as `FOR :N FETCH` says |
| Less than these are left | they are put into the tables, and it is "not found" | the same |
| `SQLERRD(3)` | the rows of this `FETCH` | all rows of the cursor up to now |

The form of the statement decides, not `--sql`. Rowsets need `WITH ROWSET POSITIONING` at the cursor.
`PRIOR ROWSET` gives the `SQLCODE` 20237 if there are less rows before it.

After the last row, and after `FETCH LAST`, Db2 tells how many rows a cursor with `INSENSITIVE` or
`SENSITIVE STATIC` has, in `SQLERRD(1)` and `SQLERRD(2)`. Only `SQLERRD(2)` is set to that number. A
program which looks at `SQLERRD(1)` then is stopped: the SQL Reference says that it has the number as
well, other documents that both are one doubleword. It is stopped as well if it looks at either
of them when it is not clear whether Db2 tells it there:

- after another `FETCH` which ends on the last row;
- for a cursor without `INSENSITIVE` and `SENSITIVE STATIC`, for which it depends on Db2;
- after a `FETCH` which has its own entry.

`SELECT ... INTO` with tables needs `sqlcode` if there are less rows than occurrences, as the
documents do not tell it. `INSERT`, `UPDATE`, `DELETE` and `EXECUTE` with tables are one
execution, for as many rows as the shortest table, `FOR :N INSERT`, `FOR :N ROWS` (Db2) or `BY :N ROWS`
(`EXECUTE` of HiRDB) say. For `INSERT ... VALUES` the `row-count` is that number if its own entry does
not have one. `statement` can leave out the `FOR :N` before the statement.

## The SQLCA as a whole

A program which moves the SQLCA as a whole (`MOVE SQLCA TO SAVED`) or passes it to another program (`CALL "ERR" USING SQLCA`) goes on, also after a statement which leaves a field of it not known. It is stopped where something looks at that field.

- In `run`, compiled programs and Java the bytes of the field are marked, also in the copy and in the program which gets the SQLCA. A look at them ends the program: "S-ROWS is used, but what is in it is not known, as it comes from ...". `SET P TO ADDRESS OF` such an item is no look at them: older versions ended there.
- To move a number of the SQLCA or the ORACA itself (`MOVE SQLERRD(5) TO WHERE-AT`) is no look: the program ends where it looks at the item. `STRING`, `UNSTRING`, `INSPECT` and `TRIM`, `UPPER-CASE`, `LOWER-CASE` and `REVERSE` move characters which are not known on too. They are a look only where they have to compare one, or make a number of it. In Java the program ends at these statements and functions.
- A dynamic statement whose text has such a character ends a compiled program. `run` and Java go on, and what the statement did is not known.
- A result which COMPUTE or another arithmetic statement stores is known. After ON SIZE ERROR the item is as it was: if it was not known, it still is not.
- A look is any use of the field by any name of its storage, and of the SQLCA in another way, as `DISPLAY SQLCA` or `IF SQLCA = ...`. `INITIALIZE SQLCA` and `LENGTH OF SQLCA` are none.
- DISPLAY and ACCEPT of a screen, EXEC CICS, EXEC DLI, INVOKE, and the statements for JSON, XML and messages end the program only if an item which they read has marked bytes, as `EXEC CICS RETURN ... COMMAREA(SQLCA)`. With other items they go on. Java does the same for INVOKE, JSON and XML; it does not translate the others.
- LINK and XCTL give the marks of the COMMAREA to the program which they start. For INVOKE each argument has to be known, also one which the method only fills: give it a value first.
- When a CICS task ends while a START is pending, by RETURN or GOBACK, the CWA and what LOAD with HOLD loaded must have no marked bytes, as the next task gets a copy of them, even if it never looks at them. The run ends with "the CWA is used, but what is in it is not known, as it comes from ...", or "what LOAD loaded of TABLE1 is used, ...". Give the field a value there before the task ends, as `MOVE 0 TO CWA-ROWS`.
- A program which gets its SQLCA from the program which calls it (`PROCEDURE DIVISION USING SQLCA`) and executes SQL marks the field too. The calling program is stopped where it looks at it, also by names of its own.

These fields can be not known:

| SQL | Field | After |
| --- | --- | --- |
| all | `SQLSTATE` | an error whose answer in the description has no `sqlstate` |
| all | `SQLERRD(3)` | `INSERT`, `UPDATE`, `DELETE` or `MERGE` whose answer has no `row-count` |
| Pro*COBOL | `SQLERRD(3)` | a NULL without an indicator, ORA-01405 (`USQ032`), and SQL-02112 of host tables (`USQ035`) |
| Pro*COBOL | `SQLERRD(3)` | any other statement which failed (`USQ118`), and `CALL`, `CREATE MATERIALIZED VIEW ... AS SELECT` and `EXPLAIN PLAN` (`USQ119`): [SQLERRD(3) after an error](#sqlerrd3-after-an-error) |
| Pro*COBOL | `SQLERRMC`, `SQLERRML` | ORA-01405 of the releases for which no manual gives the text (`USQ017`) |
| Pro*COBOL | `SQLERRD(5)` | the cases of `USQ076` |
| Pro*COBOL | `SQLSTATE`, `SQLWARN` | [a block which gives a longer text](#texts-which-a-block-gives) |
| Pro*COBOL | `SQLWARN`, `SQLSTATE` | the cases of `USQ115`, as UPDATE and DELETE without WHERE ([flags which are not known](sqlca.md#flags-which-are-not-known)) |
| OpenESQL through ODBC | `SQLSTATE` | an error of OpenESQL itself, as -19701 (hqm1742952528237), and +1 after rows which a dynamic statement discarded (ezh1742952515167) |
| OpenESQL through ODBC | `SQLERRMC`, `SQLERRML` | -19701 and -19702 (`USQ059`), and a value which was cut (`USQ083`) |
| OpenESQL | `SQLERRD(3)` | -19425, a NULL without an indicator in a `FETCH` with `ANSI92ENTRY` ([errors of cursors](openesql.md#errors-of-cursors-null-and-execute-immediate)) |
| OpenESQL | `SQLERRMC`, `SQLERRML` | -19519, a `FETCH` of a cursor which is not open, with `ANSI92ENTRY` |

**Compiled programs.** They end where `run` does. A version without this rule did otherwise for the fields other than `SQLERRD(3)`:

| The compiled program | Such a version | Now |
| --- | --- | --- |
| names the field, but does not come to the look | stopped at the SQL statement | goes on |
| looks at the field | stopped at the SQL statement | ends at the look; what it displayed before stays |
| looks at the field in a copy of the SQLCA, or in a program which got it | went on with what the field had before the statement | ends at the look |

For OpenESQL through ODBC the first two rows are true of `run` too, for `SQLSTATE` and `SQLERRMC`. A program which looks at one of them now ends after the statement was executed. This matters for a dynamic statement which changes data and returns rows, as `EXECUTE IMMEDIATE` of `INSERT ... RETURNING`: it ends with SQLCODE +1, for which there is no SQLSTATE. With AUTOCOMMIT the change is committed when the program ends at the look; without it the change is rolled back, as the run fails.

- After a dynamic statement look at SQLCODE first, and not at SQLSTATE where it is +1. This goes on:

```cobol
           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC
           IF SQLCODE = 1
               DISPLAY "ROWS DISCARDED"
           ELSE
               DISPLAY "SQLSTATE " SQLSTATE
           END-IF
```

- If the program must stop before the change, give the directive `SQL(TESTSQLSTATE)`: the statement is then refused before the driver executes it. `WHENEVER` goes by SQLSTATE with it ([directives](openesql.md)).

Test: `dynamic_sql_through_odbc_jmt1742952515913`.

In the last case of the table, look at the field only where it is known, or give what makes it known, as below. An example, with a copy of the SQLCA of Pro\*COBOL:

```cobol
       01 SAVED-SQLCA.
           05 FILLER PIC X(112).
           05 SAVED-OFFSET PIC S9(9) COMP-5.
           05 FILLER PIC X(20).
```

```cobol
           EXEC SQL COMMIT END-EXEC
           IF SQLCODE NOT = 0
               DISPLAY "FAILED AT " SQLERRD(5)
           END-IF
           MOVE SQLCA TO SAVED-SQLCA
           DISPLAY "COMMITTED"
           DISPLAY "OFFSET " SAVED-OFFSET
```

The `IF` is not taken after a COMMIT without an error, so the program goes on, displays `COMMITTED`, and ends at the last DISPLAY:

```text
SAVED-OFFSET is used, but what is in it is not known, as it comes from not supported: the program looks at SQLERRD(5) after COMMIT
```

A version without this rule stopped at the COMMIT, as the program names `SQLERRD(5)`. Without the `IF` it displayed the offset which was there before the COMMIT. Without the last DISPLAY the program now runs to its end. To keep it, accept the point with `--unspecified USQ076=unguaranteed`: it displays 0.

**Who is affected.** `check`, `run`, `compile` and `java` give one warning for each such program, at the first move or CALL: "the SQLCA goes as a whole to a copy or to another program. ...". Its ID is `check.sql.sqlca-not-filled` ([json.md](../json.md#ids)). It is for a group with `SQLCODE` which is named `SQLCA` or has another field of the SQLCA, not for a record of the program's own with only an `SQLCODE`. It says what to do, names the fields above, and those which are never filled, in which the copy has what the program put there itself:

| SQL | Not filled | Source |
| --- | --- | --- |
| Pro*COBOL | `SQLERRD(1)`, `(2)`, `(4)`, `(6)`, reserved for future use | Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9 |
| OpenESQL | `SQLERRD(1)`, `(2)`, `(4)`, `(5)`, `(6)`; the first two are the number and the severity of an error of the server | HRDBRHESQL15 of Visual COBOL 11.0, iaf1742952518103 of 12.0 |
| Db2 | `SQLERRD(1)`, `(4)`, `(5)`, `(6)`, and `(2)` but after a `FETCH` which tells the rows of a static cursor | Db2 12 for z/OS SQL Reference, SC27-8859-02, Table 236, p. 2423 |

There is no warning for HiRDB yet, as the fields which Cobaltite does not fill there are not compared with its manual.

**What to do.** Nothing, if the copy is only asked for `SQLCODE` and what is always known. Otherwise give `sqlstate`, `row-count` and `parse-offset` in the answers of the description, and an indicator to each host variable which can get a NULL.

Tests: `the_sqlca_as_a_whole_goes_on_until_a_look_8_9`, `the_sqlca_of_the_program_which_calls_8_9`, `the_sqlca_as_a_whole_after_an_own_error_of_open_esql_hqm1742952528237`, `the_sqlca_of_gen_sqlca_as_a_whole_guid_f3afccf2`, `the_sqlca_as_a_whole_warns_of_fields_not_filled_8_3_4_5` and `fields_of_the_sqlca_by_other_names_of_their_storage`, `json_and_xml_after_sqlerrd5_not_known_8_3_3_4_usq076`, `invoke_after_sqlerrd5_not_known_8_3_3_4_usq076` and `characters_of_sqlerrd5_not_known_move_on_8_3_3_4_usq076` (`crates/cobaltite-interp/tests/sql/cases.rs`), `screens_after_sqlerrd5_not_known_8_3_3_4_usq076`, `exec_cics_after_sqlerrd5_not_known_8_3_3_4_usq076`, `exec_dli_after_sqlerrd5_not_known_8_3_3_4_usq076` and `copy_of_an_object_after_sqlerrd5_not_known_8_3_3_4_usq076` (`crates/cobaltite-interp/tests/sql.rs`), `the_sqlca_as_a_whole_goes_on_in_a_compiled_program_8_9_hqm1742952528237`, `parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`, `fields_by_other_names_of_their_storage_stop_a_compiled_program_8_20`, `characters_not_known_move_on_in_a_compiled_program_8_9_usq118`, `arithmetic_with_a_number_not_known_in_a_compiled_program_8_3_3_4_usq076` and `a_message_not_known_in_a_compiled_program_8_9_usq017` (`apps/cobaltite-cli/tests/compile.rs`), `a_copy_of_the_sqlca_is_a_warning_of_each_command_8_3_4_5` (`apps/cobaltite-cli/tests/json.rs`), `the_example_of_the_sqlca_as_a_whole_8_3_3_4_usq076` (`apps/cobaltite-cli/tests/guide_sqlerrd.rs`), `characters_not_known_end_a_java_program_at_the_statement_8_3_3_4_usq076` (`crates/cobaltite-java/tests/sql.rs`).

## SQLERRD(3) after an error

A program of Pro*COBOL which looks at `SQLERRD(3)` after a statement which failed ends there. The guide calls the field "undefined" then (Programmer's Guide 10.2, 8-9; 23, 8-9). The message has the code `USQ118`:

```
the program looks at SQLERRD(3) after DELETE FROM ORDERS WHERE ID = :ORDER-ID, which failed with SQLCODE -942, after which the guide calls it undefined
```

- Not after an error of an `INSERT`, `UPDATE`, `DELETE`, `FETCH` or `SELECT INTO` with host tables: it has the rows before that of the error, for `FETCH` with those of the fetches before (7-6), and the host tables have these rows. With answers, `row-count` gives the number, or else the `rows` which the answer has with its error; without both the field is not known. Only the answer to a `SELECT INTO` or a `FETCH` into host tables can have both rows and an error: the program stops at any other statement which gets such an answer, also at a `FETCH` without host tables or into a descriptor. A block of PL/SQL with a host table, also a prepared one, is no such statement, nor is a `FETCH` of a closed cursor, where `USQ077` accepts that: the end is that of `USQ118`.
- After `CALL`, `CREATE MATERIALIZED VIEW ... AS SELECT` and `EXPLAIN PLAN` which end well the guide does not tell which rows count. The end is the same, with the code `USQ119`.
- After `CREATE TABLE ... AS SELECT` it has the rows processed (README of Pro*COBOL 10.1 and 11.1, bug 414298, corrected in 8.1.5; releases before did not update the field). The README tells it of `EXECUTE IMMEDIATE`; that the statement itself does the same is our conclusion. `row-count` of the answer gives them, for every release, also those before 8.1.5. The library of the database does not tell them, so the field is not known with a database, and no option accepts a value. With a database `PREPARE` executes such a statement (9-4), so this holds after the `PREPARE`; its `EXECUTE` executes nothing and gives 0.
- `run`, Java and compiled programs end where the program looks at the field, also in a copy of the SQLCA and in a program which got it with CALL. The next statement which ends well gives it a value again.
- No look is to move or pass the SQLCA, or to move `SQLERRD(3)` to an item of the program, as `MOVE SQLERRD(3) TO WS-ROWS` before the test of `SQLCODE`. The program ends where it looks at that item. A `COMPUTE` or a condition with the field is a look, and so is a `MOVE` of the number from a copy of the SQLCA.

**Who is affected.** A program whose code for errors shows or tests the field or the whole SQLCA, as this one. The guide has such a paragraph too, which tests `SQLERRD(3) = 0` after an error of a `DELETE` (10.2, 8-13; 23, 8-15), but does not tell what is there. It ends at the second `DISPLAY`, before the `ROLLBACK`:

```cobol
           EXEC SQL WHENEVER SQLERROR DO PERFORM SQL-ERROR END-EXEC
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           STOP RUN.
       SQL-ERROR.
           MOVE SQLERRD(3) TO DELETED
           DISPLAY "SQLCODE " SQLCODE
           DISPLAY "DELETED " DELETED
           EXEC SQL ROLLBACK END-EXEC.
```

| After | A version without this check has | Now |
| --- | --- | --- |
| `INSERT`, `UPDATE`, `DELETE` or `MERGE` which failed | 0 | the program ends at the look |
| another statement which failed; `CALL`, `CREATE MATERIALIZED VIEW ... AS SELECT`, `EXPLAIN PLAN` | what the statement before left there | the program ends at the look |
| `CREATE TABLE ... AS SELECT` | what the statement before left there | `row-count` of the answer, or the program ends at the look |
| `FETCH` or `SELECT INTO` with host tables, stopped at a row by an error of the database | what the statement before left there; the host tables are as they were | the rows before the error, there and in the host tables |
| `CREATE`, `ALTER`, `DROP`, `GRANT`, `LOCK TABLE`, `SET TRANSACTION` and the like, which ended well | what the statement before left there | 0, as they process no rows |

So this program shows 0, and not the rows of the `UPDATE`. Move the field to an item of the program before the next statement:

```cobol
           EXEC SQL UPDATE ORDERS SET STATE = 'X' END-EXEC
           EXEC SQL LOCK TABLE ORDERS IN SHARE MODE END-EXEC
           MOVE SQLERRD(3) TO UPDATED
           DISPLAY "UPDATED " UPDATED
```

**What to do.** Look at `SQLERRD(3)` only after a statement which ended well:

```cobol
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           IF SQLCODE = 0
               MOVE SQLERRD(3) TO DELETED
               DISPLAY "DELETED " DELETED
           ELSE
               DISPLAY "FAILED"
           END-IF
```

Without a change of the program, accept 0 after such a statement. `compile` takes the same option:

```
cobaltite run --dialect ibm --sql oracle --preprocess --input input.toml --unspecified USQ118=unguaranteed PROG.cbl
```

`run` gives a warning with the code then, for each such statement of a program which looks at the field anywhere, also if this run does not come to the look. `USQ119=unguaranteed` does the same for the other statements.

Tests: `the_example_of_sqlerrd3_after_an_error_8_9`, `the_example_of_sqlerrd3_after_a_definition_statement_8_9` (`apps/cobaltite-cli/tests/guide_sqlerrd.rs`), `rows_processed_after_a_failure_are_undefined_8_9_usq118`, `rows_of_an_answer_before_its_error_7_6_8_9`, `rows_processed_by_call_and_create_as_select_8_9_usq119` (`crates/cobaltite-interp/tests/sql/cases.rs`), `rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119` (`apps/cobaltite-cli/tests/compile.rs`), `rows_of_host_tables_before_an_error_7_6`, `rows_processed_which_the_database_does_not_tell_8_9_usq118` (`apps/cobaltite-cli/tests/oracle.rs`).

## Keywords of Pro*COBOL as names

A variable may have the name of one of the keywords of Pro*COBOL (G appendix B on B-1 to B-3; 256 words, the same in 10.1, 10.2 and 11.2); such names are not refused.

- Appendix B says that such a name cannot be "used as variables in your program(s)", but 2-5 says that "any valid COBOL identifier can be used as a host variable identifier".
- The manual's own programs and examples declare variables with these names and use them in SQL: `CONTEXT` (`EXEC SQL CONTEXT ALLOCATE :CONTEXT`) in the Sample Program ORACON (chapter 12 of 10.1, 10.2, 11.2 and 26), `PRECISION` and `SCALE` in Sample Program 10 (11-33), `FILENAME` and `DIRECTORY` (13-6, 13-19), `DATA` (10-15), and `HOUR` and `MINUTE` (4-17).
- "An error may result if they are used as the name of a database object such as a column" (B-1) is the database, which is not here.

All versions say the same:

- The rule is in appendix C of the Programmer's Guide 8.1.5 to 9.2 ("should not be used" in 8.1.5 and 8.1.6, "cannot" from 9.0) and appendix B of 10.1 to 26, whose lists all have HOUR, PRECISION, SCALE and CONTEXT.
- The guides of 8.0.5 to 26 have the host variables HOUR, PRECISION and SCALE in their examples, from 8.1.6 on `:CONTEXT` too.
- The guide of 8.0.5 lists only the reserved words of Oracle8 (appendix C), for "database objects", and the Precompilers 1.8 Programmer's Guide (appendix B) the reserved words of Oracle, which "cannot be redefined", and its keywords, which "can be redefined"; neither has the rule.

The names of programs are not refused either: Table B-1 (B-3) of "Reserved Namespaces" asks to "avoid" names of subprograms which begin as those of the libraries of Oracle (O, S, L, NS...), "because of potential name conflicts" when they are linked; it names no symbols.

### Reserved words of PL/SQL in SQL

In SQL it is the reserved words of PL/SQL which Pro\*COBOL refuses as names: it "generates an error when PL/SQL reserved words are used in SQL statements", unless they are in double quotes (SQLCHECK: 14-28 of the Programmer's Guide 10.2, the same in 8.1.5 to 26; 7-35 of 8.0.5 and chapter 6 of the Precompilers 1.8 Programmer's Guide with SQLCHECK=SYNTAX or SEMANTICS, SYNTAX being its default).

- With SQLCHECK=NONE of 1.8 and 8.0.5, in `precompiler-options`, with `--precompiler-option`, or in EXEC ORACLE OPTION from where it is on, they are not reported.
- From 8.1.5 on SQLCHECK has no NONE (14-28 of 10.2), which is then refused.
- SQLCHECK in the program cannot be higher than from outside it (7-35 of 8.0.5).

Strict mode with `--sql oracle` reports them with the list of the PL/SQL of the same release:

- appendix E or F of the PL/SQL User's Guide and Reference 2.3 (for 1.8), 8.0, 8.1.5, 8.1.6 (8.1.6 and 8.1.7), 9.0.1 and 9.2 (9.2 and 10.1), and Table D-1 of 10.2;
- Table D-1 of the PL/SQL Language Reference 11.1 and 11.2 to 26 (85 words, the same in all of them).

The list of 9.0.1 breaks off after TYPE, at "UI", in its HTML, its PDF and the copy of the Wayback Machine; up to there it is that of 9.2 word for word, and the 21 words of 9.2 after TYPE are in the lists of 8.1.6 and 9.2 both, so they are taken for 9.0 too. That of 2.3 is an image.

Where they are reported:

- Reported where a name names a database object: a table, its schema and alias, the alias of a column, and the columns of DECLARE TABLE, of the lists of INSERT and SET and of expressions.
- Not reported: the pseudocolumns and functions without arguments which are reserved words, CURRVAL, LEVEL, NEXTVAL, ROWID (also after a table), ROWLABEL, ROWNUM, SYSDATE, UID and USER (Tables 3-2 and 3-3 of the Precompilers 1.8 Programmer's Guide); a host variable; anything in PL/SQL.
- Those of later releases, as ORA_ROWSCN or SYSTIMESTAMP, are not reserved words, and a column may have their names.

### SQLCHECK of Pro\*COBOL

Strict mode follows SQLCHECK as the page of the option says: with SYNTAX, the default, a block of PL/SQL is reported; with SEMANTICS (or FULL) the names of the data manipulation statements are checked against DECLARE TABLE. Running a program does not depend on SQLCHECK.

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed" (Programmer's Guide 19c, 14.7.54, GUID-314BF652; 10.2, 14-28; 8.0.5, 7-35, also for NONE; chapter 6 of the Precompilers 1.8 Programmer's Guide). "You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block" (6.1.4, GUID-10E4FE55). CALL is no block and is not reported.
- With SEMANTICS the tables of SELECT, INSERT, UPDATE, DELETE and the query of DECLARE CURSOR (the statements which 14.7.54 names) must be in a DECLARE TABLE unless USERID is given: "every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement" (D.3.1.2, GUID-5667B44F).
- With USERID Pro*COBOL reads the other tables from the data dictionary, which strict mode does not; but "A DECLARE TABLE definition overrides a data dictionary definition", so the columns of a declared table are still checked (D.3, GUID-A93A8256).
- A column is reported when it is not in the DECLARE TABLE of its table: qualified by the table or its alias, or unqualified where every table of the statement is declared with its columns. The name before a column is that of the nearest query around it which has it in its FROM, as a subquery can use an alias again; the query of an INSERT does not see the table which the INSERT changes. A name of three parts is `schema.table.column`, or `alias.column.attribute` of an object type (chapter 5 of the SQL Language Reference 19), whichever the tables of the statement tell.
- SQLCHECK lowered in the program (EXEC ORACLE OPTION) holds from where it stands.
- Test `sqlcheck_semantics_of_pro_cobol`.

Not checked, and why:

- Statements with AT, as "Pro*COBOL checks only the syntax of remote data manipulation statements"; tables of a database link (`@`).
- The names in a block of PL/SQL, which may be those of the block itself; MERGE and the other statements, which 14.7.54 does not name.
- Unqualified columns beside a table of the data dictionary, a common table expression, a derived table or JSON_TABLE, whose columns strict mode does not know.
- Columns, also qualified by the alias, of a table with `PIVOT`, `UNPIVOT`, `MATCH_RECOGNIZE`, `HIERARCHIES` or a list of names for its columns: the alias names the result, which has columns of its own.
- The pseudocolumns of chapter 3 of the SQL Language Reference 19 and the functions without arguments (CURRENT_DATE, SYSTIMESTAMP and the others), NULL, and the aliases of the select list.
- 14.7.54 and 6.1.4 also ask for USERID with a block of PL/SQL, while D.3.1.2 says a check without connecting works "as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block". Strict mode cannot tell such calls from the block's own subprograms, so it does not ask for USERID.

MAXLITERAL in the program counts once, before the first EXEC SQL statement: "Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement" (14.7.31, GUID-EF5CB1FC). Strict mode reports such a statement; it changes nothing when the program runs.

## Binary host variables of more than 8 bytes without Pro*COBOL

Without the options of Pro*COBOL and the directive `SQL` of OpenESQL, a binary host variable of more than 8 bytes is refused before anything runs, as no precompiler which the SQL can be for takes one. This is for programs of Micro Focus, whose binary items have more than 8 bytes with 19 digits or more or with `X(9)` or more.

- Old and new:

  | Program | Old | New |
  | --- | --- | --- |
  | `EXEC SQL` with a host variable such as `PIC S9(19) COMP-5` or `PIC X(9) COMP-X`, without the options of a precompiler | ran, with the number in all bytes of the item | refused before the run |
  | The same with `PIC S9(18) COMP-5` or `COMP-3` | runs | runs |

- The message is `… is a binary item of 9 bytes, as none of the precompilers it can be for takes an integer of more than 8 bytes: Db2 …, OpenESQL … and Pro*COBOL …`. With HiRDB it says that no manual at hand gives an integer of more than 8 bytes for it.
- What to do: give the program the options of the precompiler it is written for ([Pro*COBOL](README.md), [OpenESQL](openesql.md)), which have the same limit, or take a packed item as the host variable and move it:

```cobol
01 HOST-BIG PIC S9(19) COMP-3.
01 BIG PIC S9(19) COMP-5.
PROCEDURE DIVISION.
    EXEC SQL SELECT TOTAL INTO :HOST-BIG FROM T END-EXEC.
    MOVE HOST-BIG TO BIG.
    IF BIG = 1234567890123456789 DISPLAY 'SAME'.
```

- Evidence:
  - Db2 has `S9(4)`, `S9(9)` and `S9(18)` as the only binary integers (Db2 12 Application Programming and SQL Guide, SC27-8845-02, p. 328). `COMP-3` is DECIMAL, of up to 31 digits (p. 354 and 355).
  - The largest integer of OpenESQL, BIGINT, has 8 bytes (BKDBDBDTYPS008), as has that of Pro*COBOL (10.2, 4-5).
  - The manual of HiRDB [could not be read](../../evidence/sql.md#hirdb-binary-host-variables).
- Tests: `binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328` and, for the example, `guide_of_binary_items_of_more_than_8_bytes_without_pro_cobol_sc27_8845_p354`.

## Numbers in binary host variables of Pro*COBOL

A number goes into a COMP-5 host variable if its bytes hold it, whatever its PICTURE is: `PIC S9(4) COMP-5` takes -32768 to 32767, `S9(9)` what 4 bytes hold and `S9(18)` what 8 bytes hold, with the rules of Micro Focus as with those of IBM.

| Host variable | Limit |
| --- | --- |
| COMP-5, and COMP under `MAKESYN "COMP-5" = "COMP"` | its bytes |
| COMP under NOTRUNC of Micro Focus | its bytes |
| COMP whose numbers are cut to its PICTURE | its PICTURE; a number which only the bytes hold is the point `USQ097`: refused by default, whole at `unguaranteed` ([unspecified behaviour](../../unspecified-behaviour.md)) |
| An item without a sign | 0 to 65535 in 2 bytes, 0 to 4294967295 in 4 bytes, 0 to 9223372036854775807 in 8 bytes |

- Evidence:
  - INTEGER "is a signed, 2-byte, 4-byte, or 8-byte binary number" (10.2, 4-5), and "you can convert a CHAR value of 1234 to a 2-byte integer. But, you cannot convert a CHAR value of 65543 (number too large)" (4-31).
  - COMP-5 of Micro Focus holds a number up to the largest for which its storage has space; the 9s only decide a size error (HRLHLHCLANU943, gor1gbCfj_mv7KpGDb7mTQ). NOTRUNC does the same for COMP (HRCDRHCDIR73).
- A binary item of more than 8 bytes, as Micro Focus has with 19 digits or more, `X(9)` or `COMP-5 (16)`, is refused as a host variable: INTEGER has 2, 4 or 8 bytes (10.2, 4-5; test `binary_items_of_more_than_8_bytes_refused_4_5`). So is one to which `EXEC SQL VAR` gives `INTEGER` or `UNSIGNED`; with `RAW` its bytes go as they are (test `binary_items_of_more_than_8_bytes_in_groups_and_with_var_4_5`).
- It holds for SELECT INTO, FETCH, tables, groups, indicators, descriptors, blocks and CALL.
- A number beyond the bytes is ORA-01455, SQLSTATE 22003 (4-31, Table 8-4 on 8-24): see [Numbers](sqlca.md#numbers).
- An item without a sign takes the numbers of an unsigned integer in 2 and 4 bytes, with the rules of every compiler: "unsigned comp will be treated as a 2 or 4 byte unsigned integer" (readme of Pro*COBOL 8.0.5, w28.htm; the same in those of 10.1 and 11.1). The guide, that of 19c and 26 too, allows only signed items here (Table 4-6, note 4), so declare new ones with `S`. It sends 40000 as 40000, not as a negative number. A number below 0 is refused. In 8 bytes, which the readme does not name, a number above the most of a signed INTEGER (4-5) is refused in both directions, but for `EXEC SQL VAR ... IS UNSIGNED`.
- Arithmetic, DISPLAY and SQL take what such an item holds whole, in run and in Java alike, at `unguaranteed` of `USQ097` too; a store of COBOL into COMP is still cut to its PICTURE.
- These limits are for what Oracle gives. What a CALL, EXEC CICS or OpenESQL gives goes by the item itself: COMP-5 of Micro Focus takes what its bytes hold, 65535 in `PIC 9(4) COMP-5` too (HRLHLHCLANU943; `SQL_SMALLINT` of OpenESQL is `PIC S9(4) COMP-5`, uie1742952528511; CICS TS 5.3 Application Programming Guide, p. 26).
- Java does not translate programs with NOTRUNC binary items.
- Tests: `numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943` (run and Java), `numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73` (run), `numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2` (run and Java), compiled `sql-oracle-comp-whole-mf`, `sql-oracle-comp-refused-mf`, `sql-oracle-unsigned-ibm`, `sql-oracle-unsigned-mf` and `sql-oracle-unsigned-8-bytes-mf`; for items without a sign `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` and `unsigned_numbers_of_8_bytes_sent_4_5_readme_8_0_5_w28` (run and Java); for arithmetic `arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943` (run and Java) and, without SQL, `arithmetic_with_all_the_bytes_of_comp_5_hrlhlhclanu943`; for Oracle Database `tests/oracle/comp5mf.cbl`. Outside Pro*COBOL: `numbers_of_calls_in_comp_5_of_micro_focus_hrlhlhclanu943`, `halfwords_beyond_the_picture_in_comp_5_sc34_7401_p26_hrlhlhclanu943`, `numbers_in_comp_5_of_open_esql_by_their_bytes_uie1742952528511_hrlhlhclanu943`.

## EXEC SQL VAR and ARRAYLEN of Pro*COBOL

`EXEC SQL VAR` gives a host variable an external datatype of Pro*COBOL (G 4-34 to 4-36, E-66), which changes what it sends and what it receives. A host variable of `PIC N` or `PIC G` cannot have a VAR.

- `CHARF` keeps trailing blanks, `VARCHAR2` strips them, `STRING` and `CHARZ` end with LOW-VALUE, and `RAW` sends the bytes as they are. What they get for NULL and for a shorter text: [texts and NULL](sqlca.md#texts-and-null-in-host-variables).
- `VARCHAR`, `VARRAW`, `LONG VARCHAR` and `LONG VARRAW` have a length field before the data (which a group can hold as its first item), in the byte order of the machine (below).
- The scale of `DECIMAL` and `DISPLAY` rounds the value.
- ANSI dynamic SQL takes its type code and length from the VAR when `TYPE` and `LENGTH` are not set.
- `NUMBER` and `VARNUM` hold the internal format of Oracle numbers (an exponent byte and up to 20 base-100 digits, G 8.0.5 4-13, Table 4-13 on 4-38 of 10.2), which a number of the description is put in. Only the bytes of the number are set, after a length byte for VARNUM, and the rest stays as it was. On input NUMBER takes all bytes of the host variable, VARNUM as many as its length byte says.
- `DATE` holds the 7 bytes of Table 4-3 on 4-4, which a text `YYYY-MM-DD` or `YYYY-MM-DD HH:MI:SS` of the description is put in (a negative year is before the Common Era), and which input gives as `YYYY-MM-DD HH:MI:SS`.
- `{ hex = ... }` puts its bytes as they are into any of them.
- `ROWID` keeps the bytes of the description and of the host variable as they are: the manuals say that one "can assume nothing about its contents" (10.2, 4-7) and that its size is system-specific (8.0.5, 4-14).
- `CONVBUFSZ` has no effect, as there is no conversion between character sets.

The length field of `VARCHAR`, `VARRAW`, `LONG VARCHAR` and `LONG VARRAW` is read and written in the byte order of the machine, which the rules tell (`run.byte-order`); without that rule the program is refused.

- "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)" (Programmer's Guide 19c, F.1.2, GUID-5EBBE48C; 23 and 26 the same; Getting Started for Windows 10.2, 2-2).
- That sentence is in the appendix for Windows (Net Express). That it holds on every little-endian machine, Linux too, is an inference: the guides tell no byte order for other platforms; they name Linux and Windows little-endian and Solaris big-endian only for PIC N (23, 4.14, "Platform Endianness Support"), and the INTEGER type has "the order of the bytes in a word" platform-dependent (19c, 4.1.2.8, GUID-282854D2).
- A host variable of `PIC X(n)` holds it in its first 2 or 4 bytes. A group holds it in its first item when that is a binary item of those bytes in the order of the machine: COMP with the rules of IBM, COMP-5 with those of Micro Focus, or COMP under `MAKESYN "COMP-5" = "COMP"`, with which Appendix F builds the programs (GUID-68A666E6). Any other group (one item, three or more, a first item which is not binary, or one of another size) is the point `USQ054`: the guides do not tell how SQLLIB takes it. It is refused by default; at `unguaranteed` the bytes of the group are taken as they are (`raw-bytes`), length field and text alike.
- With little-endian rules a length field which is, or is in, a COMP, BINARY or COMP-4 item, which is big-endian there, is the point `USQ053`, refused at every level before the program runs: no manual tells whether the precompiler makes the item COMP-5 without the option COMP5. With [COMP5=YES](procobol-options.md#procobol-comp5) it is COMP-5 and runs (Getting Started for Windows 10.2, 2-2).
- Tests: `var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c` and `var_length_field_big_endian_usq053_guid_5ebbe48c` (with a COMP length item under `$SET MAKESYN "COMP-5" = "COMP"` and the rules of Micro Focus, which runs) and `var_group_of_another_shape_usq054` (the rules of IBM and of Micro Focus, at the default level, `measured` and `unguaranteed`) (sql/cases.rs, which the Java runtime runs too), and with a database `apps/cobaltite-cli/tests/oracle/varmf.cbl`.
- The DATA of ANSI dynamic SQL whose TYPE is 9, 15, 94 or 95 has its length field in the same order (see "Descriptors of Pro*COBOL"; test `ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`, and `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl` with a database).

With a database, `RAW`, `VARRAW`, `LONG RAW` and `LONG VARRAW` go as a RAW of their bytes and get a RAW or LONG RAW column as its bytes, with no conversion; any other host variable gets such a column as hexadecimal characters.

- Table 4-9 on 4-31 of the Programmer's Guide 10.2 has RAW and VARRAW I/O with the internal RAW; its note 3 has the hexadecimal format for the character types. "RAW data is like CHAR data, except that Oracle assumes nothing about the meaning of RAW data and does no character set conversions" (23, 4.1.2.15; VARRAW 4.1.2.22).
- So Cobaltite defines a RAW or LONG RAW column as it is where SELECT INTO, a FETCH of the cursor, or the first FETCH of a cursor variable puts it into such a host variable, and binds such a host variable of RETURNING ... INTO as a RAW, whose bytes it gets, in the interpreter, compiled programs and Java alike.
- A column is defined once for a cursor, at OPEN, as for `PIC N`. Refused, before anything is fetched: a FETCH which puts a column into another kind of host variable than another FETCH of the same cursor, or than the first FETCH of the same cursor variable, either way; and a FETCH into an ANSI descriptor or an SQLDA from a cursor which another FETCH puts into such a host variable.
- In a block of PL/SQL, static or dynamic, and in CALL, also INTO, such a host variable goes as a RAW and gets the bytes of the value which the block gives it.
  - What it does not hold as it is, is refused after the block, before any host variable gets a value: more bytes than it has, as the guide tells only of a text that a block cuts it (26, 6.1.3.2, 6.5.2); fewer than a fixed `RAW` has (`USQ070`); more than the length field of a `VARRAW` was before the block (`USQ096`). Fewer than the data of a `VARRAW` are `USQ078`, below.
  - A host variable which the block only reads gets nothing, so the data of a `VARRAW` after its length stay as they were.
    - The text of the block tells it, also for an argument of a function of SQL or of `UTL_RAW`.
    - For an argument of another procedure or function Cobaltite asks the database before the block runs, where the length field is less than the data: `DBMS_SQL.PARSE` compiles the block, without executing it, with an expression in the place of the host variable, which only an `IN` parameter takes (PL/SQL Packages and Types Reference 19, GUID-9723D6EA). In a block with a host table or a cursor variable it asks with the block in a branch which is not taken.
    - Not told so: `OUT` and `IN OUT` parameters. There such a `VARRAW` is `USQ078` after the block, unless the block gives it as many bytes as its data have. The interpreter of PL/SQL tells the parameter itself. In a block with a host table Java refuses one of length 0 which is an argument for such a parameter with a message of its own, not `USQ078`, as the driver gives `NULL` for it.
    - In Java an `IN` argument of `CALL` keeps its value too. The driver gives `NULL` for it, so Java asks the database before the `CALL`; where that does not tell, the `CALL` is refused before it runs: [a prepared CALL](databases.md#procobol-prepared-call).
  - Within the block, a value which is longer than the host variable is read back whole, without ORA-06502, and a shorter one which the block gives it later is what the host variable gets. Cobaltite binds a RAW with 32767 bytes and a text with at least 8191 characters, not with the size of the item ([evidence](../../evidence/sql.md#procobol-raw-bind-of-a-block-t0526)).
  - A `LONG RAW` of more than 32767 bytes goes there as a LONG RAW, which PL/SQL does not take as a RAW (ORA-06502, measured on Oracle Database Free 23.26.4). Java refuses it before the block is sent.
  - A host table of `RAW`, `VARRAW` or `LONG VARRAW` in a block is a PL/SQL table of RAW, as Table 6-1 (10.2, 6-11) has it, with `ARRAYLEN` too. Each element gets its bytes, and is refused or kept as above.
    - Whether a block only reads is told for the table as a whole. A block which reads an element and gives one a value gives back all of them: another `VARRAW` element with fewer bytes than its data is `USQ078`, and one with a length of 0 is NULL, so ORA-01405 without an indicator, both after the block ran.
    - With a database, a block which only gives elements values and reads none has the table as OUT, a host table of texts or numbers too: each element before the last one which gets a value and gets none itself comes back NULL, and those after it stay ([measured](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)).
    - Java alone refuses, after the block ran, a table of `RAW` (at a database in JA16SJIS one of texts too) whose elements are only arguments of a call with an `OUT` or `IN OUT` parameter, if an element before the largest subscript comes back as it was, and no call surely had it. A loop whose index surely runs from one number to another names its elements, as `FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP`; with any other subscript that is any element ([Java](../../translation/java.md)).
    - Refused before the block runs: a host table of `LONG RAW`, for which Table 6-1 has no row, and an element of more than 32767 bytes, the most of a RAW of PL/SQL.
    - Java alone refuses one which the block has as a whole, such as an argument of a procedure, not by its elements: the values of a PL/SQL table which the JDBC driver binds "can be only numeric or string" ([evidence](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)).
    - Tests: `tests/oracle/rawtable.cbl` and `a_host_table_of_raw_in_a_block_t0656` and `a_host_table_which_a_block_only_gives_values_t0656` of `tests/oracle.rs`; for `LONG RAW`, `raw-table-block` of `tests/oracle-refused`.
  - Tests: `tests/oracle/rawblock.cbl` (run, compiled, Java, the interpreter of PL/SQL and the answers), `a_raw_in_a_block_or_call_t0526` of `tests/oracle.rs`, `a_raw_bind_of_a_block_t0526` of `sql/oracle.rs`, and `raw-block`, `raw-block-longer`, `raw-block-shorter` and `raw-block-rest` of `tests/oracle-refused`.
- An item of an ANSI descriptor whose DATA is of TYPE VARRAW (15), RAW (23), LONG RAW (24) or LONG VARRAW (95) gets a RAW column as its bytes too (Oracle codes, TYPE_CODE=ORACLE, 10.2, Table 10-3 on 10-9). The TYPE is known only at the FETCH, after OPEN defined the column as a text, so the hexadecimal characters which it comes as are made its bytes again, which they are exactly (note 3); a later FETCH of the same cursor into character items or into host variables of PIC X gets the hexadecimal characters (`tests/oracle/ansiraw.cbl`, run, compiled, Java and with the answers).
- An item of an ANSI descriptor without DATA, read by GET DESCRIPTOR, keeps a RAW column as its bytes when its TYPE is one of those four, or its negative with TYPE_CODE=ANSI, as the TYPE is "the external type of your host variable" (10.2, 10-12).
  - Its LENGTH counts bytes: a longer RAW is cut, with the INDICATOR its length and SQLWARN1.
  - GET DESCRIPTOR DATA gives the bytes to a host variable of `EXEC SQL VAR ... IS RAW` and the like. From such an item into another kind of host variable, or from an item of another TYPE into one of those, it is refused: point `USQ071` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
  - Tests: `tests/oracle/ansiraw-get.cbl` and, with TYPE_CODE=ANSI, `ansiraw-get-ansi.cbl` (run, compiled, Java and with the answers), `tests/oracle-sjis/raw-descriptor-long.cbl` (beside a LONG at a database in JA16SJIS), `ansi_raw_items_without_data_10_12_4_31` (interpreter and Java).
- A buffer of an SQLDA of Method 4 whose SELDVTYP is VARRAW (15), RAW (23), LONG RAW (24) or LONG VARRAW (95) gets a RAW column as its bytes, in the formats of EXEC SQL VAR, as "These codes determine how Oracle data is converted when stored in the data buffers" (10.2, 11-7; Table 11-2 on 11-12). A later FETCH with SELDVTYP 1 gets the hexadecimal characters (`tests/oracle/sqldaraw.cbl`, run, compiled, Java and with the answers).
- A group under `VARRAW` or `LONG VARRAW`, a length item and the data (10.2, 4-6, 4-8; 23, 4.1.2.22), gets the bytes and their number in its length item, with the database and with `{ hex = ... }` of the answers, as a `PIC X(n)` host variable does (`varraw_groups_get_bytes_table_4_9_4_1_2_22` of `crates/cobaltite-interp/tests/sql/cases.rs`, run and Java, and `varmf.cbl`).
- Tests: `apps/cobaltite-cli/tests/oracle/varmf.cbl` (SELECT INTO, a cursor, a cursor variable, RETURNING ... INTO, LONG RAW into LONG VARRAW, DUMP of a VARRAW), `raw-fetch-mixed`, `raw-variable-mixed`, `raw-variable-later` and `raw-descriptor-mixed` of `tests/oracle-refused` (run, compiled and Java), and `raw_columns_into_raw_host_variables_are_bytes_table_4_9` of `sql/oracle.rs`.
- A RAW longer than its host variable (the data of a `VARRAW` or `LONG VARRAW`, a fixed `RAW` or `LONG RAW`) is cut to the bytes which fit, with no error: SQLWARN0 and SQLWARN1 are 'W', SQLSTATE is 01004, and the indicator gets the length of the column value (10.2, 4-18, 4-19; with DBMS=V7 or V8, 7-4), as for a text.
  - Refused as for a text: no indicator with MODE=ORACLE (4-20 against 5-5), and a host table without an indicator table with DBMS=V7 or V8 and the release 8.0 (8.0.5, 10-6).
  - Refused also: a block which gives such bytes. The guide tells that a block cuts [a text](#texts-which-a-block-gives), not that it cuts a RAW (26, 6.1.3.2, 6.5.2).
  - Tests: `raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4` of `crates/cobaltite-interp/tests/sql/cases.rs` (run and Java), `rawcut.cbl` of `tests/oracle` (the database and the answers: run, compiled and Java).
- A RAW, or a text such as a VARCHAR2 column gives, of fewer bytes than a fixed `RAW` or `LONG RAW` host variable is the point `USQ070`, refused at every level, as no page tells what the rest of the host variable gets ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql); tests `raw_shorter_than_a_fixed_raw_usq070`, `raw-shorter` and `raw-shorter-text` of `tests/oracle-refused`).
- A `VARRAW` or `LONG VARRAW` (a `PIC X(n)` or a group) that gets fewer bytes than its data holds gets them and their number in its length field (4-8), but no page tells what the rest of the data gets: the point `USQ078` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)). `run` leaves those bytes not known, so a program that uses them ends there; the bytes it got, and the host variable as an input host variable, are known. Compiled programs and Java refuse the statement, as they keep no such marks of parts of fields (tests `varraw_rest_is_not_known_usq078_4_8`, `varraw-rest` of `tests/oracle-refused`).
- A value cut for its host variable whose length is too large for the indicator, a 2-byte integer, sets the indicator to -2 (10.2, 4-19, 5-3), a text and a RAW alike; a length that a 2-byte integer holds but the PICTURE of the indicator does not is refused before the host variable gets anything, for COMP as the point `USQ097`, which `unguaranteed` accepts (test `indicator_minus_2_where_the_length_is_too_large_4_19_5_3`, run and Java; with Oracle Database Free `tests/oracle/indminus2.cbl`, a LONG RAW, and `indminus2-long.cbl`, a LONG, a CHARF which Java refuses with the database as its JDBC driver binds no fixed CHAR of more than 32766 characters, see [java.md](../../translation/java.md)).
- A group of `VARRAW` whose length field is 0 is bound in a block with no byte, in Java as in `run` (6-8; test `an_empty_varraw_group_bound_in_a_block_4_8_6_8`).

`EXEC SQL ARRAYLEN` names the host variable which holds the dimension of a host table (G 6-12, 6-13): a statement uses that many elements, or fewer if the table is shorter.

- When a host table of `EXECUTE ... USING` has `ARRAYLEN ... EXECUTE`, each host variable there has to be such a table or a scalar, else the program is in error, as Pro*COBOL gives an error when it precompiles (6-13).
- A host table in a block of PL/SQL (`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`) is passed whole, or as many elements as ARRAYLEN says, and the block is executed once (6-11, 6-12): `with` gives the elements, as `NAMES(1)`.
- A block, or a procedure it calls, can also give such a table back, OUT or IN OUT, as Sample Program 9 does
  (6-10, 6-18 to 6-21): `sets` gives its elements, as `"NAMES(2)" = "X"`, and those it does not give keep their
  values, but for those of a table which the block only gives values. `sets` cannot give the table itself, nor an element beyond those passed.
- Where the block only gives elements of the table values, by `:=`, `INTO` or `OUT`, and reads none, each element before the last which `sets` gives, and which it does not give, comes back NULL, as Oracle has the table as OUT then.
  - It is -1 in the indicator, or ORA-01405 without one. The interpreter of PL/SQL does the same.
  - Where the elements are arguments of a call, the text does not tell the parameter, so `sets` has to give what an OUT parameter leaves NULL, as `"NAMES(1)" = { null = true }`.
  - Tests: `host_tables_which_a_block_only_gives_values_6_10` (run and Java), `host_tables_which_a_block_only_gives_values_by_the_interpreter_6_10`, and with a database `a_host_table_which_a_block_only_gives_values_t0656`.

A block of PL/SQL, or `CALL`, which gives back NULL has `{ null = true }` in `sets`, as `sets = { COMM = { null = true } }`. It is the same with `[database]`.

- With an indicator the host variable is left as it is and the indicator gets -1, as a value sets it to 0 (G 6-2, 6-9).
- Without one it is ORA-01405 with SQLSTATE 22002, whatever UNSAFE_NULL is, as the option "has no effect on host variables in an embedded PL/SQL block" (14-30). The host variable is left. As the manual does not tell what the other host variables of the block get then, none is set, and a program which uses one of them before it is given a value ends there.

Pro*COBOL treats a group of two items at level 49 as a VARCHAR only with `VARCHAR=YES`; with the default `VARCHAR=NO` it is a group of two host variables. Its text can have `JUSTIFIED` from 12.1 on ([before that](sqlca.md#justified-host-variables)). A VARCHAR of `PIC N` or `PIC G` is refused (G 4-21, 14-31).

`EXPLAIN PLAN`, `AUDIT`, `NOAUDIT`, `ANALYZE` and `COMMENT ON` are parsed. AUDIT, NOAUDIT, ANALYZE and COMMENT are data definition statements, which commit before and after themselves as the other data definition statements do (SQL Language Reference 23, chapter 10).

`CALL "SQLGLM"` and `CALL "SQLGLS"` work in the interpreter and in compiled programs:

- `CALL "SQLGLM"` gives the full message of the last answer with `message` (`SQLERRMC` holds its first 70 bytes and `SQLERRML` their length), cut to MAX-SIZE and at most 512 bytes, blank-padded in MSG-TEXT, with its length in MSG-LENGTH. The Programmer's Guide of 8.0.5 to 26 gives no format of the message beyond that of SQLERRMC; the message is what `message` of the description has.
- `CALL "SQLGLS"` gives the text of the most recently parsed SQL statement — of a prepared statement after PREPARE, or the dynamic statement of EXECUTE IMMEDIATE and EXECUTE — blank-padded in SQLSTM, its length in STMLEN (0 if there is none or the buffer is invalid), and its SQL function code of Table 8-8 in SQLFC (0 for CONNECT, COMMIT, FETCH, ROLLBACK and RELEASE).
  - SQLSTM gets the bytes which Pro\*COBOL has for the text, in the interpreter, compiled programs and Java alike. These are the bytes of the source or of the host variable of dynamic SQL, in the character set of NLS_LANG (12.2, 4-33; GUID-50BE1BB8), cut before a character; STMLEN counts bytes.
  - A character which the encoding has at two codes keeps the code of the source (GUID-372A5104): X'8790' of Shift_JIS for ≒ comes back as X'8790', not as X'81E0', the code of JA16SJIS.
  - Refused where those bytes are not known, two codes of one character in the text or a text not read from a file, but only when such a character lies within the bytes given (STMLEN); the bytes before it are given. A prepared statement keeps its codes until EXECUTE and OPEN.
  - Also refused: a text with characters other than ASCII when the description does not tell NLS_LANG, and a character which the set of NLS_LANG does not have (US7ASCII when NLS_LANG is not set). A static text meets this only with a host variable whose name is not ASCII: the name is in the text which Pro\*COBOL has, but not in the one which goes to the database. Test: `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (also in Java).
  - Tests: `sqlgls_gives_the_codes_of_the_source_8_16` (cobaltite-interp tests/sql/cases.rs, also in Java); tests/compile/sql-oracle-sqlgls-sjis.cbl (cobaltite-cli, compiled as with `run`).

`CALL "SQLROWIDGET" USING context rowid` puts the ROWID of the last row inserted, updated or selected in that runtime context into the universal ROWID `rowid` (G 10.2, 4-27). It works in the interpreter, in compiled programs and in Java:

- The ROWID comes from `rowid` in the answer of that statement, or with `[database]` from the database. Oracle Database Free 23 gives one after `INSERT`, `UPDATE` and `DELETE` (that of the last row), but none after a query, even `FOR UPDATE`, nor after a block of PL/SQL, so with `[database]` a call after those is refused. Tests: `sqlrowidget_of_pro_cobol` in crates/cobaltite-interp/tests/sql/cases.rs, apps/cobaltite-cli/tests/compile/sql-oracle-rowid and tests/oracle/rowidget.
- Both arguments must be allocated: the context by `CONTEXT ALLOCATE`, the ROWID by `ALLOCATE`. Otherwise the call is refused, as the manual says that they have to be, but not what happens then (4-27).
- Refused: a call after a statement which found no row or ended with an error, or whose answer has no `rowid`, or for which the database gave none. A call before any such statement in the context is refused too. The manual does not say what SQLROWIDGET gives then.

<a id="sqlrowidget"></a>

The default runtime context of `SQLROWIDGET` is a null address or 0 `BY VALUE`, and works in the interpreter and in compiled programs; Java refuses it. The guide passes `NULL`, or `BY VALUE` an item of `S9(9) COMP VALUE 0` "If your compiler does not allow using the figurative constant NULL in a CALL statement" (G 10.2, 4-27; 26ai, 4.8.1).

- `CALL "SQLROWIDGET" USING NULL rowid`, the form of the guide, where the dialect allows `NULL` as an argument: GnuCOBOL, which passes a null address for it ([compatibility.md](../../dialects/compatibility/README.md#null-as-an-argument-of-call)). Micro Focus, IBM, NetCOBOL, Hitachi, RM/COBOL, ISO 1985 and cobc `-std=cobol85` refuse it, each with its page.
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid` with `01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`, in every dialect which has `BY VALUE`. Another value `BY VALUE` is refused, as the guide passes only 0 so.
- `CALL "SQLROWIDGET" USING OMITTED rowid`, as `OMITTED` passes the null address that `NULL` stands for: "equivalent to passing a null address" (Micro Focus, HRLHLHPDF804); the program which is called finds the address of the parameter NULL (IBM, "Testing for OMITTED arguments", Enterprise COBOL 6.4 Programming Guide, p. 567; RM/COBOL Language Reference Manual, second edition, p. 281; cobc 3.2, measured).
- An item of `SQL-CONTEXT` which holds 0 (after `CONTEXT FREE`, E-15) passed `BY REFERENCE` is still a context which is not allocated, not the default one: the routine gets its address, not a null one.
- An item of `SQL-ROWID` or another handle without a `VALUE` starts null where pointers do, as with GnuCOBOL, whose items without a `VALUE` get a first value.
- Java refuses the translation of a call with the context `BY VALUE`, and of any `CALL` with `OMITTED` or `NULL`, as `CobolSql.sqllib` is not told how an argument is passed yet.
- Tests: `sqlrowidget_in_the_default_context_of_pro_cobol` in crates/cobaltite-interp/tests/sql/cases.rs (GnuCOBOL with `NULL`, IBM and Micro Focus with `OMITTED` and 0 `BY VALUE`); apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc (GnuCOBOL, `NULL`) and sql-oracle-rowid-default (Micro Focus, 0 `BY VALUE` and `OMITTED`), each with a `.shows`; with Oracle Database Free tests/oracle/rowidget-default (IBM, 0 `BY VALUE`).

Without a `message`, a statement which ends with "no data found", SQLCODE +1403 or +100 with MODE=ANSI, gets `ORA-01403: no data found` in SQLERRMC and its length in SQLERRML, with answers and with `[database]`:

- SQLERRMC holds "the message text for the error code stored in SQLCODE" (Programmer's Guide 12.2, 8-9, 8-13; the same in 8.0.5 and 26).
- The text is that of Oracle Database Error Messages 8.0.5 (15-111), 11.2 (3-39), 12.2 (68-47) and 21 (72-59), the same in all of them.

A text of dynamic SQL which begins with `BEGIN` or `DECLARE` is a block of PL/SQL: in `PREPARE` and `EXECUTE ... USING`, all host variables are in USING, and the answer gives the output ones back with `sets`, named by the host variable of USING or by the placeholder of the block; the tables in the block are found from its statements (G 9-22).

A text which begins with `CALL` gives its values back in the same way: [a prepared CALL](databases.md#procobol-prepared-call). A `CALL` whose text has a function which only SQL has, as `DECODE`, is refused before it runs where the database must tell its parameters (with `plsql = "interpreter"` the `CALL` runs and gives its ORA-06550 PLS-00204, SQLCODE -6550): write the function in PL/SQL, as `CASE` for `DECODE`.

<a id="procobol-groups-and-for"></a>

## Groups, indicators and FOR of Pro*COBOL

A group is a host variable in `INTO` of `SELECT` and `FETCH` and in `VALUES` of `INSERT`, where it stands for its items (G 4-17). `FOR :n` limits how many elements of the host tables are processed (G 7-12, 7-13).

```cobol
01 EMP.
   05 EMP-ID     PIC S9(4) COMP.
   05 EMP-NAME   PIC X(10).
01 EMP-IND.
   05 EMP-ID-I   PIC S9(4) COMP.
   05 EMP-NAME-I PIC S9(4) COMP.
01 NAME-TAB.
   05 NAME-T     PIC X(10) OCCURS 3.
01 ONE-NAME      PIC X(10).
PROCEDURE DIVISION.
    MOVE 1 TO EMP-ID. MOVE "SMITH" TO EMP-NAME NAME-T(2).
    MOVE 0 TO EMP-ID-I EMP-NAME-I.
    EXEC SQL INSERT INTO STAFF VALUES (:EMP:EMP-IND) END-EXEC.
    EXEC SQL DELETE FROM STAFF WHERE ID = :EMP.EMP-ID END-EXEC.
    MOVE NAME-T(2) TO ONE-NAME.
    EXEC SQL UPDATE STAFF SET NAME = :ONE-NAME END-EXEC.
```

What runs:

- The indicator of a group is a group, of which there can be fewer items than in the group, the first ones, or an elementary indicator table (G 4-20). That of a group with tables is a group of indicator tables (G 7-4). That of a table of groups is a table of groups, or one elementary indicator table (G 7-15, 7-16), which is the point [`USQ139`](../../unspecified-behaviour.md#points-of-exec-sql) at a row where it matters for which column it is. A shorter elementary indicator table for an elementary host table is refused.
- `:V :I` is `:V:I`, with a blank or a new line between them (G 2-5, 4-19).
- `FOR` above the smallest table processes as many elements as that table has (G E-24, E-35, E-42, E-65; for `EXECUTE` inferred from E-30). With single items the statement is executed once, whatever the number above 0 is (G E-30, E-34, E-41).
- `FOR` of 0 executes nothing (G 8.0.5, 10-12). What the SQLCA has then is the point `USQ138`: the program ends where it looks at it. `OPEN` with `FOR` of 0 is refused at the statement, and so is a number below 0 from release 8.1 on (7-13): execute the statement only if the number is above 0.
- A literal, `FOR 25 INSERT`, runs from release 8.1 on, with the finding [`lint.sql.for-literal`](../lint.md): 7-13 calls it illegal, and the syntax of each statement has it (E-23, E-30, E-34, E-40). In release 8.0 it is refused (8.0.5, 10-12).

These forms ran before with the answers of a description, some with a database too, and are refused now, before the program runs. The message names the page.

| Form | Message has | Write |
| --- | --- | --- |
| a group in `WHERE`, `SET`, an expression, `USING`, `CALL`, `CONNECT`, `PREPARE FROM` or a call in a block | `a group is a host variable only in INTO of SELECT and FETCH and in VALUES of INSERT` | its items, `:G.K, :G.V`; for a table of groups a table for each item; for two items of level 49 the option `VARCHAR=YES` |
| a group in `INTO` of `RETURNING`, `VALUES` of `MERGE` or a statement of a block | `USQ137` | its items, or `--unspecified USQ137=unguaranteed` |
| `:G:I` with one item as the indicator of a group | `the indicator of a group is a group or a table of indicators` | a group of indicators |
| an indicator which is not `PIC S9(4) COMP`, `COMP-5` or `BINARY` | `one is a signed integer of 2 bytes` | `PIC S9(4) COMP` |
| `:T(1)`, `:T(J)` and `:V(1:2)` outside of a block | `has a subscript or is a part of an item` | `MOVE` it to an item without `OCCURS` |
| an item of a table of groups by itself, `:TG.K` | `is an item of the table` | the whole table, `:TG`, or a table for each item |
| the same where the table has a table or a group in it | `which has a table or a group in it` | `MOVE` the elements to a table which is in no other, and use that |
| a `PIC A` item | `a PIC A item cannot be a host variable` | `PIC X` |
| an edited item | `an edited item cannot be a host variable` | `MOVE` it to or from an item which is not edited |
| a binary item with decimals, `PIC S9(4)V99 COMP` | `is an integer, without a scale` | `COMP-3` |
| `FOR` before `SELECT`, `CALL`, `EXECUTE IMMEDIATE` or a static block | `FOR cannot be used in a SELECT statement`, `FOR stands before`, `has no FOR` | a cursor and `FOR :n FETCH`; `PREPARE` and `FOR :n EXECUTE` |
| `FOR :n OPEN` of a query; of a prepared one at the `OPEN` | `not for a query` | `OPEN` without `FOR` |
| release 8.0: a table of groups; a single item beside a table in `VALUES` | `the release 8.0` | a table for each item |

One form gives another result with a database: a host variable which is twice in a statement, once with an indicator, as in `UPDATE T SET A = :V:I, B = :V` with `I` = -1.

- Before: NULL in `A` and in `B`, without a message.
- Now: NULL in `A`, the value of `V` in `B`, as each use has its own indicator (G 4-19).
- What to do: where both have to be NULL, write the indicator at both, `A = :V:I, B = :V:I`. Look at rows which such a statement has stored.

Tests: `groups_in_values_4_17_4_20`, `groups_and_indicators_which_are_refused_4_20_7_4_7_16`, `groups_elsewhere_4_17_pcb_00204`, `for_of_pro_cobol_7_12_7_13_e_30_e_42`, `for_of_pro_cobol_refused_7_12_7_13`, `no_host_variables_of_pro_cobol_4_13_4_16_7_3`, `indicators_after_a_blank_4_19`, `the_guide_of_groups_and_for`; with a database tests/oracle/hostgroups and hostfor.

## Texts which a block gives

A block of PL/SQL or a CALL which gives a VARCHAR, or a `PIC X` with `PICX=VARCHAR2`, a longer text than it holds cuts the text, without an error; its indicator variable gets the length of the whole text (Pro*COBOL Programmer's Guide 26, 6.1.3.2 and 6.5.2; the same in 8.0.5 to 23). This holds for the database, the interpreter and the answers of a description, in run, compiled and in Java. A `PIC X` with `PICX=CHARF`, the default, is the point `USQ051` instead ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).

With `PICX=VARCHAR2`:

```cobol
01 NAME PIC X(5).
01 I PIC S9(4) COMP-5.
    EXEC SQL EXECUTE
      BEGIN :NAME:I := 'abcdef'; END;
    END-EXEC.
```

`NAME` is `abcde`, `I` is 6 and SQLCODE is 0.

**Who has to act.** No guide tells whether SQLWARN and SQLSTATE 01004 report this cut, as they do for a column. A program which looks at them after such a block stops, with a message which names the host variable:

- It says: "a block or CALL which gave :NAME a longer text than it holds: … tells that it is cut with no exception and that the indicator gets its length, but not whether SQLWARN and SQLSTATE 01004 tell it".
- `run`, a compiled program and Java stop where the program looks at them. One which names them only in a statement which is not executed goes on.
- By any name of their storage: SQLWARN0 to SQLWARN7, an item or a condition (level 88) under SQLSTATE or SQLWARN, and an item which redefines them. One which only moves or passes [the SQLCA as a whole](#the-sqlca-as-a-whole) goes on, also compiled.
- The stop has no code, so `--unspecified` does not change it.
- It concerns a program which reads SQLWARN or SQLSTATE, has WHENEVER SQLWARNING with an action, or has the ORACA save the text of the statement at a warning (ORASTXTF 2).
- What to do: read the indicator instead, which is greater than 0 after a cut, or make the host variable long enough. The next SQL statement sets SQLWARN and SQLSTATE again.

**CHAR padded by PL/SQL.** A text of 8191 characters or more with only blanks after what fits is refused where the host variable has an indicator: the length would be that of Cobaltite's bind. Leave out the indicator, or give the host variable a CHAR variable of the length wanted.

Tests: `blocks_which_give_back_a_text_too_long` of `crates/cobaltite-interp/tests/sql/cases.rs` (run and Java), `a_text_cut_by_a_block_stops_a_compiled_program_which_looks_at_sqlwarn_6_1_3_2` of `apps/cobaltite-cli/tests/compile.rs`, `textblock.cbl` of `apps/cobaltite-cli/tests/oracle` (the database, the interpreter and the answers) and `text-block-warned` of `tests/oracle-refused`.

## Pseudotypes of Pro*COBOL

`SQL-CURSOR`, `SQL-CONTEXT`, `SQL-ROWID`, `SQL-BLOB`, `SQL-CLOB`, `SQL-NCLOB` and `SQL-BFILE` are
pseudotypes of Pro*COBOL for host variables without a picture (G Table 4-6 on 4-12, 4-25, 6-23, 12-6, 13-5).
What the precompiler makes of them is mostly not told: a `SQL-CURSOR` variable "is implemented as a COBOL
group item in the code that Pro*COBOL generates" (6-22), without its fields, and the others are handles to
memory which `ALLOCATE` gives (E-7, E-37). Checked in the Programmer's Guide of 8.0.5 to 26, the Release Notes
of 12.1 to 23, the Precompilers 1.8 Programmer's Guide and the Pro*COBOL 1.8 Supplement: no version tells more.
Here they are opaque handles. `SQL-CONTEXT` has the 4 bytes of the `S9(9) COMP` items which the manual's
example passes to a subprogram that redeclares them as `SQL-CONTEXT` (12-5, 12-6), and counts as a signed
binary number of 9 digits. The others have the length of an address of the dialect, and count as pointer
items, so COBOL statements do not compute with them, and the description of the input puts no value into them.

## Handles and runtime contexts of Pro*COBOL

`ALLOCATE :v` and `FREE :v` take a host variable of `SQL-CURSOR`, `SQL-ROWID`, `SQL-BLOB`, `SQL-CLOB`,
`SQL-NCLOB` or `SQL-BFILE`, and `CONTEXT ALLOCATE :c` and `CONTEXT FREE :c` one of `SQL-CONTEXT` (E-7, E-14,
E-15, E-37, 13-6); another one is refused. None asks the database, except that with a database an internal
LOB of `ALLOCATE` is made empty there (see below): `ALLOCATE` puts a new handle into the
variable, which is not 0, and `FREE` gives it back. `CONTEXT FREE` puts a null pointer, 0, into the variable
(E-15); `FREE` does not, as the manual does not say so. `FREE` of a handle which is not allocated, or no
more, stops the run, as the manual only says that it has to be (E-15, E-37). `ALLOCATE` and `FREE` of a
table of locators are for as many elements as `FOR :n` says, or for all (13-6).

`CONTEXT USE :c` and `CONTEXT USE DEFAULT` count for the executable statements after them in the source, as
`WHENEVER` does (12-6, E-15). Each runtime context has its own connections (12-7, example 1), so here its own
prepared statements, open cursors and descriptors: a cursor opened in one is not open in another. A statement
after `CONTEXT USE :c` with a context which is not allocated stops the run (12-6, E-15).

A host variable of `SQL-CONTEXT` in any other SQL statement is refused: a runtime context has no external
datatype (Table 4-6 on 4-12), and the guide takes one only in `CONTEXT ALLOCATE`, `USE` and `FREE` and in
`CALL "SQLROWIDGET"` (12-6, 4-27, E-14, E-15). Test: `handles_of_pro_cobol` in
crates/cobaltite-interp/tests/sql/cases.rs.

`ENABLE THREADS` needs the precompiler option THREADS=YES, and is refused without it (E-27). It must be
executed once, before all other executable statements (12-6, E-27); a second one, or one after another
statement, stops the run, as the manual does not say which error it is. With THREADS=YES each executable
statement other than `ENABLE THREADS`, `CONTEXT ALLOCATE` and `CONTEXT FREE` must be after a `CONTEXT USE` of
a context, not of `DEFAULT`, or it is refused, as the precompiler does (12-5, 14-29). The threads themselves
are not started here: COBOL starts them, not SQL.

## Cursor variables of Pro*COBOL

A cursor variable, of `SQL-CURSOR`, is opened by a block of PL/SQL, directly with `OPEN :cv FOR ...` or by
a stored procedure which it calls (6-23, 6-24). Its answer gives the rows of the query in `opens`, by the name
of the host variable, which must have been allocated:

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

Opening one which is open opens it again, as `OPEN ... FOR` of PL/SQL does. `FETCH :cv INTO ...` gets the next
row, or the next rows into tables, as `FETCH` of a cursor does: with NOT FOUND when there are fewer, and
SQLERRD(3) counting all which were fetched (6-24, 8-6); an answer for the `FETCH` itself is taken first. It has
no other form, nor a descriptor (6-24). `CLOSE :cv` closes it (6-25), and `FREE :cv` too. `FETCH` of a cursor
variable which is not allocated or not open stops the run, as the manual only says that it cannot be done
(6-25). After `COMMIT` or `ROLLBACK` a `FETCH` needs an answer, as whether the cursor variable is still open
depends on its query, which Pro*COBOL does not see. A cursor variable in `USING` of dynamic SQL is refused, and
so is `opens` in the answer of a block of dynamic SQL: "Cursor variables are not supported in dynamic SQL" (6-27).

## LOBs of Pro*COBOL

A locator of `SQL-BLOB`, `SQL-CLOB` or `SQL-NCLOB` gets an empty LOB from `ALLOCATE` (13-5); one of `SQL-BFILE` has no file until `LOB FILE SET` or a statement gives it one (13-6). NULL is a locator which is not initialized, and needs no indicator (13-8).

- A statement which gets a LOB into such a host variable takes it from its answer: the text of a CLOB or NCLOB, a text or `{ hex = "..." }` for a BLOB, and `"directory/filename"` for a BFILE, split at the first `/`.
- The other way round, a locator in `VALUES` or `WITH` gives the database the text of the CLOB, the bytes of the BLOB in hexadecimal, two upper-case digits each, or `directory/filename`, and NULL if it is not initialized.
- A host variable of `SQL-ROWID` keeps the text which an answer gives it in the same way.
- A block of PL/SQL, also one of dynamic SQL, sets a locator through the `sets` of its answer, as an OUT or IN OUT parameter, which the manual implies when it allows only IN for a locator written through the LOB Buffering Subsystem and not flushed (13-7). Such a locator, and `SELECT` into a locator for which buffering is enabled, stop the run.

The files of BFILEs are in the description of the input, by the alias of their `DIRECTORY` and their `FILENAME`
as `LOB FILE SET` or `BFILENAME` give them, which must be the same, also in case:

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # or a text
```

The statements of LOBs (13-8 to 13-19, E-42 to E-50) are executed without asking the database. Amounts and
offsets are of bytes for BLOBs and BFILEs, of characters for CLOBs and NCLOBs, and an offset starts at 1, which
is also its default (13-7, 13-8):

- `READ` reads from the offset into the buffer, whose length is `WITH LENGTH`, else that of the host variable,
  the text of `VARCHAR`, or what follows the length field of `EXEC SQL VAR`; characters are put in as UTF-8,
  and only as many as fit. An amount of 0, or one larger than the buffer, reads by polling: each `READ` gives
  the next piece, and the one which reaches the end gives NOT FOUND, 1403 or what MODE makes of it, with the
  amount of that last piece (13-15, 13-20). Read at once, NOT FOUND comes only when the offset is after the
  end. A CLOB is padded with spaces in a buffer of fixed length; for a BLOB the rest of the buffer is left as
  it was. A BFILE must have been opened by that locator (13-16).
- `WRITE` writes the buffer at the offset, or at the end with `APPEND`, with zero bytes or spaces before it if
  that is after the end; `ONE`, the default, writes the amount, which the buffer must have; `FIRST`, `NEXT` and
  `LAST` write each piece after the one before, and `LAST` puts the sum into the amount, which must not be
  less than that of `FIRST` (13-17). `NEXT` and `LAST` with an offset are refused, as the manual does not
  have one there.
- `COPY` and `LOAD FROM FILE` stop at the end of the source without an error, and fill a gap with zero bytes
  or spaces (13-10, 13-14). `LOAD` puts the bytes of the file into a CLOB or an NCLOB as AL16UTF16, pairs
  of bytes, big-endian, as the database reads them (below), without converting them, and drops a byte left
  over; it needs a BFILE which that locator opened, as `READ` does; the manual does not say so for `LOAD`.
- `ERASE` overwrites with zero bytes or spaces up to the end, and returns how many (13-12); `TRIM` to a
  length larger than the current one is an error (13-17); `APPEND` adds a LOB of the same type (13-8).
- `ASSIGN` makes both locators refer to the same LOB, or file (13-9); a BFILE is open only by the locator
  which opened it (13-14).
- `CREATE TEMPORARY` gives an empty temporary LOB, and `FREE TEMPORARY` frees it and leaves the locator not
  initialized (13-10, 13-13).
- `OPEN` opens a LOB READ ONLY, its default, or READ WRITE, and `CLOSE` closes it; for an internal LOB that is
  of the LOB, for a BFILE of the locator (13-14). At most 32 LOBs and 10 BFILEs are open at once, the latter
  being the default of `SESSION_MAX_OPEN_FILES`. `FILE CLOSE ALL` closes all BFILEs (13-12).
- Two errors come from DBMS_LOB, whose routines the statements are "a functional equivalent" to (13-4,
  Table 13-1), as with the database.
  - `LOAD FROM FILE` and `COPY` of an amount of 0 give ORA-21560 and change nothing: LOADFROMFILE and COPY take
    only an amount of 1 or more (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-25F5EE35, GUID-092C14BA,
    GUID-4D20E628). Measured on Oracle Database Free 23.26.4, this comes before the error of a BFILE which is not
    open or whose file does not exist, of a row which is not locked, and of a LOB opened READ ONLY; so the answers
    give it there too, where they refuse a larger amount. The empty LOB which `ALLOCATE` gave stays `USQ004`.
  - `FILE CLOSE ALL` gives ORA-22289 in a session in which no BFILE was opened: FILECLOSEALL raises UNOPENED_FILE
    when "No file has been opened in the session" (GUID-027FBE8C, GUID-35960696). Measured on Oracle Database Free
    23.26.4: no error once one was opened, also after it was closed or its OPEN failed, until CONNECT begins another
    session. After REQUEST BEGIN, which may replace the connection (26, 5.10), it is refused in a session in which
    one was opened, as only the database knows whether the session goes on. After COMMIT or ROLLBACK with RELEASE,
    which logs off (10.2, 3-11), and before CONNECT, it is the point `USQ067`, as every statement which needs a
    session ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
  - The texts are those which Oracle Database Free 23.26.4 gave with NLS_LANG in AMERICAN: "ORA-21560: argument
    at position 3 is null, invalid, or out of range" and "ORA-22289: cannot perform FILECLOSEALL operation on an
    unopened file or LOB". With another language in NLS_LANG the statement is refused, as the text is not known.
  - Tests: `lob_errors_of_dbms_lob` and `lob_amount_zero` (interpreter and Java) and `lob_points_measured_usq006_usq007_usq008`
    (tests/oracle.rs: the database, the answers and Java alike).
- Errors which the Database Error Messages give with their cause, the same with the answers as with the database:
  - `OPEN ... READ WRITE` of a LOB of a table whose row the statement which got it did not lock gives ORA-22292 when no
    transaction was started (Database Error Messages 19, 84-11; 10.2, 14-43).
  - Measured on Oracle Database Free 23.26.4, such a transaction is one which changed or locked a row: OPEN READ WRITE worked
    after an UPDATE of a row or a SELECT ... FOR UPDATE, also of another row, and gave ORA-22292 with no transaction, after
    SAVEPOINT, an UPDATE of no row, a failed INSERT, LOCK TABLE, SET TRANSACTION READ ONLY or a data definition statement.
    It comes before ORA-22293 of a LOB open already (`USQ007`). A temporary LOB opens READ WRITE without a transaction.
  - So the answers give ORA-22292 when no statement since the end of the transaction may lock rows; after one which may,
    they refuse at every level, as only the database knows whether a row was locked. REQUEST BEGIN keeps the transaction unless it replaces the connection (26, 5.10), so it is such a statement too; REQUEST END rolls back.
  - The text is "ORA-22292: cannot open a LOB in read/write mode without a transaction"; with another language in NLS_LANG
    the statement is refused.
  - Tests: `lob_open_read_write_without_transaction` (interpreter and Java) and `lob_open_read_write_without_transaction_84_11`
    (tests/oracle.rs).
  - `COPY` and `LOAD FROM FILE` from an offset after the end of the source give ORA-22994 (Database Error Messages 19,
    84-38) and change nothing. The guide says only that reaching the end of the source while copying is no error (13-10,
    13-14), which stays so: what is left is copied.
  - Measured on Oracle Database Free 23.26.4: `COPY` takes the offset 1 of an empty source, copies nothing and writes no
    fillers after the end of the target; `LOAD FROM FILE` gives ORA-22994 also from the offset 1 of an empty file.
    `COPY` gives it after a target opened READ ONLY or whose row is not locked (`USQ060`, `USQ061`); `LOAD FROM FILE`
    before them, and after a temporary target opened READ ONLY (`USQ062`) and a BFILE which is not open (`USQ008`).
  - The text is "ORA-22994: source offset is beyond the end of the source LOB"; with another language in NLS_LANG the
    statement is refused. With a database, `COPY` goes as it is and `LOAD FROM FILE` with nothing left gets the amount
    asked, so the database gives these errors.
  - Tests: `lob_after_the_end_of_the_source` (interpreter and Java) and `lob_copy_and_load_after_the_end_84_38`
    (tests/oracle.rs).
- `DESCRIBE` puts the attributes into their host variables, and SQLERRD(3) tells how many (13-18, 13-19).
  `DIRECTORY` and `FILENAME` are cut to fit, and their indicator gets their length then. `CHUNKSIZE` is
  refused, as the database chooses it.
- `ENABLE BUFFERING`, `DISABLE BUFFERING` and `FLUSH BUFFER` follow whether buffering is enabled; writes are
  made at once, but as with the LOB Buffering Subsystem, other statements than `ASSIGN`, `READ` and `WRITE`
  with such a locator, writing after the end, `DISABLE BUFFERING` before `FLUSH`, and `COMMIT` before it,
  are refused (13-7, 13-11).

The manual calls these errors, without saying which; they stop the run:

- a LOB or BFILE which is not initialized; a locator which is not allocated;
- types which differ in `APPEND`, `ASSIGN` and `COPY`;
- a BFILE where only an internal LOB is meant, or the other way round;
- writing to a LOB opened READ ONLY, or to a BFILE;
- closing what is not open;
- `COMMIT` while a LOB is open (13-9);
- locators of different databases in one statement (13-7);
- a locator which a statement at another connection or in another runtime context got, also as a host variable of
  `INSERT`, `UPDATE` or a query (13-3, 13-7), with a database too;
- an amount or offset beyond 4 gigabytes (13-7).

What the manual leaves open stops the run as well:

- changing the empty LOB of `ALLOCATE`, which is in no table;
- changing a LOB of a table whose row was not locked, by `FOR UPDATE` or by the `INSERT` or `UPDATE` whose `RETURNING` gave it (13-5);
- a locator of a LOB of a table after its transaction ended, by `COMMIT`, `ROLLBACK` or a data definition statement (13-3);
- opening what is open.

`ROLLBACK` discards the LOBs which are open (13-9).

These rules hold for the transaction of one connection. Each runtime context of `CONTEXT USE` has its own
connections (12-6, 12-7), and each name of `AT` has one: a `COMMIT`, a `ROLLBACK` or a data definition statement
of another context or connection leaves a LOB, whether it is open and its locator as they are.

**Programs this changes:** those with LOBs in several contexts or connections, run with the answers.

- In earlier versions `COMMIT` stopped the run while a LOB of another one was open or not flushed, and a locator
  was refused after a `COMMIT` in another context. They run now.
- In earlier versions `ROLLBACK` closed the open LOBs of the other ones too, so that a later `COMMIT` there ran.
  It stops now, as the LOB is still open: close it before the `COMMIT` (13-9).
- In earlier versions a statement could read the locator of another connection. It stops now, with "has a locator
  which was got at the connection DB1, and the statement is at the default connection": give the statement the
  `AT` of the one which got the locator, or its context with `CONTEXT USE`. This holds with a database too.
- In earlier versions a statement with two locators of different connections or contexts was not checked with a database.
  It stops now, with "as its locators are of different databases", as with the answers: get both locators at one connection.

A statement which gives the locator a new LOB (`SELECT INTO`, `CREATE TEMPORARY`, `FILE SET`) can be at any
connection. Both locators of `ASSIGN` must be of one connection (13-7): a target which had a LOB of another one
needs `FREE` and `ALLOCATE` first. In a block of PL/SQL and in `CALL`, which may set it, the locator is not
looked at.

Tests: `a_transaction_of_another_session_leaves_the_lobs_13_3_13_7_13_9_12_6`,
`a_locator_of_another_session_is_refused_13_3_13_7`, and `PST330`, `PST331` and `PST345` at the database.

## COMMIT of Pro*COBOL

`COMMIT` has `COMMENT 'text'` and `FORCE 'text' [, integer]` as alternatives, and `RELEASE` comes after
`COMMIT [WORK]` or after `COMMENT`, not after `FORCE` (G E-11):
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`.
`COMMIT` with `COMMENT` ends the current transaction as `COMMIT` does; `COMMIT FORCE` commits only the
in-doubt transaction and leaves the current one, so it does not close a cursor which is FOR UPDATE (G 3-17, E-11).

## DESCRIBE

Only the `SQLDA` of Db2 is filled, with the names of columns:

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` and `length` are `SQLTYPE` and `SQLLEN`, for decimal numbers the precision and the scale. A
statement which is not a query has `columns = []`. An entry with `columns` is only for `DESCRIBE`, so
`OPEN` needs another one with `rows`. If `SQLN` is less than the number of columns, only
`SQLD` tells that; add `sqlcode = 236` if the database does so. A column of characters or graphic
characters (`SQLTYPE` 448 to 473) needs its `ccsid`, which goes into the last two bytes of `SQLDATA`; it is 65535
for `FOR BIT DATA`. Large objects are refused. `OPEN`, `FETCH` and `EXECUTE` with a
descriptor need `SQLDATA` and `SQLIND` which are pointers. A `SQLNAME` of 8 bytes which starts with `X'0000'` and has
the flag `X'0001'` in bytes 5 and 6 describes a host-variable array, with the number of its elements in bytes 7 and 8:
a `FETCH` of a rowset needs them, a `FETCH` of one row fills the first elements, and `EXECUTE ... FOR n ROWS` takes `n`
of each. Its last `SQLVAR` is for the number of rows, and has the flag `X'0002'`. In which order the bytes of the
integers, lengths and indicators there are with little-endian rules: [openesql.md](openesql.md#sqlda-order-of-bytes), also for Db2.

## Descriptors of Pro*COBOL

With `--precompiler-option DYNAMIC=ANSI`, or `MODE=ANSI`, Pro*COBOL keeps the descriptors of ANSI dynamic SQL (Pro\*COBOL Programmer's Guide 10.2, chapter 10). Without the option they are refused.

- Taken: `ALLOCATE`, `DEALLOCATE`, `SET` and `GET DESCRIPTOR`, `DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`, and `USING [SQL] DESCRIPTOR` of `EXECUTE` and `OPEN`, and `INTO [SQL] DESCRIPTOR` of `FETCH`, `EXECUTE` and `OPEN`.
- `INTO DESCRIPTOR` of `EXECUTE` and `OPEN` is for the host variables of `RETURNING` (10-17, 10-18): see [RETURNING into a descriptor](#returning-into-a-descriptor).
- The descriptors live as long as the program runs; `GLOBAL` ones are known to all files, `LOCAL` ones (the default) only to the file which allocated them.

`DESCRIBE OUTPUT` needs an answer with `columns`, each with what the database tells about the column:

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` is the type code which the database gives: an Oracle type with `TYPE_CODE=ORACLE`, an ANSI code of Table 10-1 or the negative of an Oracle code with `TYPE_CODE=ANSI`. `oracle-length` is `LENGTH`, in characters for NCHAR and otherwise in bytes. The others are optional:

- `precision`, `scale`;
- `nullable` (1 if the column can have NULL values);
- `octet-length`, `internal-length`, `character-set`;
- `national-character` (2 for NCHAR or NVARCHAR2, 1 for a character column, 0 otherwise).

A column has either `type` and `length` of Db2 or these, not both. `DESCRIBE INPUT` tells `COUNT` and the names of the bind variables, as the text of the statement has them.

The DATA of an item is converted by its TYPE as the codes of Table 11-2 (11-12) have it: TYPE_CODE=ORACLE takes those codes, TYPE_CODE=ANSI those of Table 10-1 (10-3) and the negative of an Oracle code. With value semantics TYPE has to be set before DATA. For a host variable of `PIC X(n)`, as `EXEC SQL VAR` gives them (4-6 to 4-8):

- VARCHAR (9) and VARRAW (15) have a length field of two bytes before the data;
- LONG VARCHAR (94) and LONG VARRAW (95) one of four;
- that length field is in the byte order of the machine, as SQLLIB reads and writes it (19c, F.1.2, GUID-5EBBE48C), as with `EXEC SQL VAR` (see "EXEC SQL VAR and ARRAYLEN of Pro*COBOL"): the high-order byte first with the rules of IBM, the lowest first with those of Micro Focus, for DATA and REF DATA, sent and fetched, and by GET DESCRIPTOR. Tests: `ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c` (sql/cases.rs, which the Java runtime runs too) and, with a database, `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl`;
- RAW (23) and LONG RAW (24) are the bytes as they are;
- NUMBER (2) is the bytes of the internal format of Oracle (4-7), as with `EXEC SQL VAR ... IS NUMBER`: Table
  11-2 gives it `PIC X(n)`.

VARCHAR2 (1) is for a `PIC X(n)` with any MODE. Table 11-2 tells which COBOL datatype goes with a code ("PIC X(n)
when MODE=ANSI" is the one which is VARCHAR2 by itself), not which codes may be set: "you must set the type to be
the external type of your host variable" (10-12). Sample Program 12 sets 1 for a `PIC X(80)` with DYNAMIC=ANSI only
(10-22 to 10-25), and the samples of Method 4 coerce to 1 (11-16). The guides of 8.1.5 to 26 have the same table
and samples; 8.0.5 has no ANSI dynamic SQL.

An output item needs only TYPE and LENGTH before the `FETCH`, set or from `DESCRIBE OUTPUT`. Without DATA the
`FETCH` keeps each value in the item, by its TYPE and LENGTH, and `GET DESCRIPTOR ... DATA` copies it into its
host variable, as into any host variable: a number as characters for a `PIC X`, and cut with `SQLWARN1` if it does
not fit. The guide says to set the outputs "before doing a FETCH", and "After the FETCH of the output descriptor,
use GET DESCRIPTOR to access the returned data" (10-4); ANSI value semantics "makes a copy", which only `REF DATA`
does not (10-5). Sample Program 12 does this (10-24, 10-25), in all the guides of 8.1.5 to 26.

A NULL is an error only where a host variable without an indicator gets it (10-12, 10-13):

- the `FETCH` keeps it in the item and is 0; `GET DESCRIPTOR ... DATA` without INDICATOR is then ORA-01405, SQLSTATE 22002, and with INDICATOR 0 and -1;
- with `REF DATA` the `FETCH` itself puts it into the host variable, so without `REF INDICATOR` the `FETCH` is ORA-01405 (10-6, 5-4);
- test: `a_null_of_a_descriptor_is_of_get_10_13`.

`REF DATA`, `REF INDICATOR` and `REF RETURNED_LENGTH` keep the address of the host variable: "Reference semantics uses the addresses of your host variables" (10-6).

- It is the address at the `SET`. For a parameter that is the argument of this `CALL`, also after the `CALL` has ended or when a later one has other arguments. `SET ADDRESS OF` after the `SET` does not move it.
- An input item sends what the host variable has when the statement is executed. `DATA` and `INDICATOR` without `REF` send what it had at the `SET`.
- The program stops at the `FETCH`, `EXECUTE` or `OPEN` if the storage is gone: after a `CANCEL`, or after the end of the call for LOCAL-STORAGE and for an argument `BY CONTENT`. No page says what such an address gives.
- The translation to Java refuses `REF` of a parameter of a parameterized section of Micro Focus, `PERFORM S(REFERENCE X)`: Java has the parameter with its argument only for the `PERFORM`. `run` keeps the address of the argument. Tests: `ref_of_a_section_parameter_10_6` (run), `ref_of_a_section_parameter_is_refused_in_java_10_6`.
- Test (run, compiled and Java): `ref_of_a_descriptor_keeps_an_address_10_6`.

The numbers of a descriptor (COUNT, the number of a `VALUE`, TYPE, LENGTH and the others) are in `PIC S9(9)` or `PIC S9(4)`, the indicator and RETURNED_LENGTH in `PIC S9(4)`, each COMP or COMP-5:

- the guide says COMP (10-4, 10-5); COMP-5 is a "byte-swapped integer" beside it in Table 4-6 (4-12), and what COMP becomes with COMP-5=yes (Getting Started for Windows 10.2, 2-2) or MAKESYN "COMP-5" = "COMP" (19c, F.1.2, GUID-5EBBE48C);
- an item without a sign is refused, as "Only signed numbers (PIC S...) are allowed" (4-13, note 4), and so is another usage or size; the readme which takes such items speaks of host variables with data, not of the numbers of a descriptor, whose declarations the guide gives with a sign (10-4, 10-5);
- test `ansi_numbers_in_comp5_10_4_4_12_f_1_2` (run and Java; by the rules of IBM and of Micro Focus, and with MAKESYN); for Oracle Database, `tests/oracle/ansivarmf.cbl`.

The indicator of an item follows the rules of an indicator variable (10-12; its host variable is `PIC S9(4) COMP`, 10-4), for `REF INDICATOR` and for `GET DESCRIPTOR ... = INDICATOR` alike:

- a cut value sets it to the length of the value, and to -2 if that is too large for a 2-byte integer (4-19, 5-3);
- LENGTH, the cut, the indicator and RETURNED_LENGTH of an item without DATA count alike, "in characters for NCHAR, and otherwise in bytes" (10-12): an item with NATIONAL_CHARACTER 2 in characters of UTF-16, a character item in bytes of the character set of NLS_LANG, and one of a RAW type in the bytes as they are;
- a text of the description with other characters than ASCII, for a character item, is refused by the `FETCH` if the description does not tell NLS_LANG, as its bytes are not known; so it is if the program never gets the item, or gets only its indicator;
- RETURNED_OCTET_LENGTH of an item with NATIONAL_CHARACTER 2 and no DATA is refused (point `USQ093`), as the guide does not tell in which character set its bytes count;
- a length that a 2-byte integer holds but the PICTURE of the `REF INDICATOR` does not is refused before the host variable gets anything;
- `REF DATA` with `REF INDICATOR` is a host variable with its indicator, so a cut value is no error with MODE=ORACLE either;
- tests `indicator_minus_2_in_ansi_descriptors_10_12_10_13_4_19_5_3` and `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7` (run and Java); for Oracle Database, `tests/oracle/indminus2-ansi.cbl` and `tests/oracle/ansinchar.cbl`, and in JA16SJIS `tests/oracle-sjis/indminus2-ansi-82a0.cbl` and `ansinchar-82a0.cbl`.

What is refused, as the manuals do not tell it:

- VARNUM (6) and DATE (12), whose internal formats of Oracle no COBOL datatype has (Table 4-3 on 4-4),
  and the ANSI types NUMERIC, SMALLINT, REAL, DOUBLE PRECISION, DATE and CHARACTER VARYING, as the manual does not
  say which COBOL datatypes they are for;
- LENGTH without a value with TYPE_CODE=ANSI (the default lengths are not in the manual); RETURNED_LENGTH for
  anything but VARCHAR2 (1) and LONG (8), as it is "undefined for fixed-length character types" (10-12, 10-19);
  RETURNED_LENGTH in `PIC S9(9) COMP`, which 10-4 does not allow and the example on 10-6 has;
- what the runtime errors are: SET VALUE n with n above COUNT and not above WITH MAX, OPEN or EXECUTE with a descriptor
  whose COUNT is not the number of the bind variables, and OPEN without USING for a statement which has them (10-18).
  Table 8-4 has "07008 invalid descriptor count" and "07009 invalid descriptor index", but not which
  statements give them.
  - Looked for in the Programmer's Guide 8.1.5 to 26 (chapter 10, appendix E, Table 8-4), the
  Release Notes 12.1 to 23, Getting Started 8.1.6 to 10.2, the Pro\*COBOL Supplement and the Pro\*C/C++ Programmer's
  Guide 1.8, and the SQL Language Reference 19, 23 and 26;

`FETCH ... USING DESCRIPTOR` is taken as `INTO DESCRIPTOR`: the example on 10-7 writes USING, the syntax on 10-19
INTO.

### Errors of descriptors

These statements end with an error in SQLCODE and SQLERRMC, which `WHENEVER SQLERROR` sees, and do nothing (Database Error Messages 19, 154-7). Table 8-4 has no SQLSTATE for them.

| SQLCODE | When | Example |
| --- | --- | --- |
| -2145 | The descriptor is not allocated, or no more: SET, GET, DESCRIBE, USING, INTO, DEALLOCATE. A `LOCAL` and a `GLOBAL` one of the same name are two | `PST108`, `PST251`, `PST252` |
| -2146 | ALLOCATE of a descriptor which is allocated | `PST102`, `PST253` |
| -2147 | SET VALUE n with n below 1 or above WITH MAX; GET VALUE n with n below 1 | `PST110`, `PST111`, `PST254` |
| -2148 | SET COUNT below 1 or above WITH MAX | `PST112`, `PST113`, `PST255` |
| -2150 | SET with LENGTH = 0 | `PST258` |

GET VALUE n with n above COUNT, up to WITH MAX, is "no data found", 1403 or 100 (10-11). Above WITH MAX it is open: SQL-02147 is of GET too, but the number is above COUNT as well, and no page says which counts. The program stops there (`USQ124`, `PST254`); with `--unspecified USQ124=unguaranteed` it gets "no data found", with a warning (`PST263`). The examples are programs of `apps/cobaltite-cli/tests/oracle-statements/`; test `errors_of_descriptors_sql_02145_to_02150`.

DESCRIBE INPUT or OUTPUT of more items than WITH MAX is the point `USQ161`: Sample Program 12 (10-22 to 10-23) reads a `COUNT` below 0 after both, while SQL-02149 (Database Error Messages 19, 154-7) speaks of output items (or columns) only. By default the program stops at the `DESCRIBE` and the descriptor keeps its `COUNT` and items. With `--unspecified USQ161=unguaranteed` the statement ends with SQLCODE 0, SQLSTATE 00000, `COUNT` = minus the number of items and no items, with a warning; a `FETCH ... INTO DESCRIPTOR` with `COUNT` below 0 then stores nothing and ends as the FETCH itself did.

### RETURNING into a descriptor

The items of the `INTO` descriptor of `EXECUTE` and `OPEN` are the host variables of `RETURNING` of an INSERT, UPDATE or DELETE, in their order (10-17, 10-18). Each needs its host variable by `REF DATA` (10-14).

```cobol
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 REF DATA = :RET
             END-EXEC.
           EXEC SQL EXECUTE S USING DESCRIPTOR 'in' INTO DESCRIPTOR
             'out' END-EXEC.
```

- No row is NOT FOUND, and the host variables keep their values; a NULL is -1 in `REF INDICATOR` (`PST243`, `PST244`).
- Refused where the statement runs, before it is executed: a COUNT which is not the number of these host variables (`USQ041`), an item without `REF DATA`, `INTO` for a statement without RETURNING, and RETURNING without `INTO` (`PST246` to `PST249`).
- Not yet: `FOR n`, as in the example of 10-14, and a LOB or another handle in `REF DATA`. More than one row is refused, as for a static RETURNING (`PST250`).
- Tests: `PST105`, `PST241` to `PST245` (run, compiled and Java, with a database), `returning_into_descriptor_10_17_10_18`.

### The SQLDA of Method 4

The SQLDA of Oracle dynamic SQL Method 4 is a group item of the program, named without a colon or quotes (Pro\*COBOL Programmer's Guide 10.2, chapter 11):

- `DESCRIBE [SELECT LIST FOR] statement INTO group` and `DESCRIBE BIND VARIABLES FOR statement INTO group`;
- `USING DESCRIPTOR group` of `OPEN`, `EXECUTE` and `FETCH`.

How these statements get their data:

- `DESCRIBE BIND VARIABLES FOR` takes the names of the placeholders from the text of the prepared statement, so it needs no answer.
- `DESCRIBE SELECT LIST FOR` needs one with `columns`, as for `DESCRIBE OUTPUT`; for the SQLDA `nullable` is required, and `precision` and `scale` for a NUMBER column.
- `OPEN` and `EXECUTE ... USING DESCRIPTOR` take the values of the bind variables from the buffers which the SQLDA addresses, and match an answer by their names in the text of the statement.
- `FETCH ... USING DESCRIPTOR` puts the rows into those buffers, with the types and lengths of the SQLDA.

The buffers, by external datatype:

- NUMBER (2), FLOAT (4), VARNUM (6), VARCHAR (9), ROWID (11), DATE (12), VARRAW (15), RAW (23), LONG RAW (24), LONG VARCHAR (94) and LONG VARRAW (95) have the format which EXEC SQL VAR gives them (Table 11-2 on 11-12 refers to chapter 4 for it), with the length field of VARCHAR and the like in the buffer; that length field is in the byte order of the machine, as with EXEC SQL VAR (see below). So a NUMBER column which is not coerced is fetched in the internal format of Oracle (11-14).
- DECIMAL (7) needs a conversion format string, `PP.+SS` or `PP.-SS` at the address in SELDFMT or BNDDFMT with its length in SELDFMTL or BNDDFMTL, which gives its precision and scale (11-7, 11-8). The format is only read for it, as the manual has formats only for packed decimals, and a negative scale is refused.
- Refused: STRING (5) and CHARZ (97), as Table 11-2 has them for EXEC SQL VAR only; UNSIGNED (68), as it has it as not supported; DISPLAY (91), as the SQLDA has no scale for it.

More of Method 4, as it is here:

- The SQLDA is found by the names of its fields (11-4 to 11-10): SQLDNUM, SQLDFND, and a table which
  OCCURS (SELDVAR or BNDDVAR) of SELD*/BNDD* V, FMT, VLN, FMTL, VTYP, I, H-VNAME, H-MAX-VNAMEL,
  H-CUR-VNAMEL, and optionally I-VNAME, I-MAX-VNAMEL and I-CUR-VNAMEL. SELDFCLP/BNDDFCLP and
  SELDFCRCP/BNDDFCRCP (reserved, zero, 11-10) are not looked at. `DESCRIBE statement INTO group` is
  `DESCRIBE SELECT LIST FOR` (11-17).
- `CALL "SQLADR"` stores the address of BUFFER in ADDRESS (11-10); `CALL "SQLPRC"` and `CALL "SQLPR2"`
  give the precision and scale of a length (11-14, 11-15); `CALL "SQLNUL"` clears the high bit of a datatype
  code and gives the NULL status (11-15). They work in the interpreter and in compiled programs, as the
  SQLDA does.
- DESCRIBE BIND VARIABLES FOR sets SQLDFND (negative when there are more than SQLDNUM, 11-5), the names of
  the placeholders and their lengths (and those of indicators, written `:NAME:IND`), and the datatype codes
  to zero (11-11). A `?` placeholder, whose name is not told, gets `?`. A name longer than MAX-VNAMEL is cut
  to its buffer: the buffer holds the first MAX-VNAMEL bytes of the name (Pro\*C/C++ Programmer's Guide 19,
  15.3.8 and 15.3.11; the same SQLDA as Pro\*COBOL Programmer's Guide 10.2, 11-9 and 11-10; the same holds
  for an indicator name and BNDDI-MAX-VNAMEL). The table of lengths gets the number of complete characters
  of what was stored, in the character set of NLS_LANG (15.3.9 and 15.3.12; 11-10 and 11-11): for a name
  which fits its buffer `あ` (X'82A0' in JA16SJIS) into MAX-VNAMEL 10 gives 1, and a cut name counts the
  complete characters of its stored bytes (X'82A0' of `あい` into 2 gives 1; X'82A082A282' of `あいう`
  into 5 gives 2). Whether the length of a cut name is the truncated one or the whole one is the point
  `USQ160`: by default the program stops at the `DESCRIBE` if it reads that CUR-VNAMEL table after it, and
  with `--unspecified USQ160=unguaranteed` it runs with the complete characters of the stored cut prefix,
  with a warning. A statement with RETURNING ... INTO is refused: Method 4 does not support DML RETURNING
  (11-1).
- DESCRIBE SELECT LIST FOR sets SQLDFND, the names, the internal datatype codes of Table 11-1 with the high
  bit set when the column allows NULL (11-8, 11-15), and SELDVLN: `oracle-length`, or for NUMBER the
  precision in the next-higher byte and the scale in the low byte (11-7, 11-14). The manual does not tell how
  a negative scale is written there; here the low byte is a signed byte of two's complement. Not told either
  in the Programmer's Guide 10.1 to 26, the Pro*COBOL Supplement 1.8 or the Pro*C/C++ Programmer's Guide 1.8.
- SQLPRC gives zero for "certain SQL datatypes" (11-15): here those whose scale is -127, which Table 11-4 on
  11-15 has for FLOAT, FLOAT(n), REAL and DOUBLE PRECISION; SQLPR2 gives them back.
- FETCH left-justifies characters and right-justifies numbers (11-28), and sets the indicator to -1 for a
  NULL, 0, or the length when a text is cut (11-8 has "a positive integer"; what it is, see below). A NUMBER of the rows of the description goes into a
  character buffer as the description writes it, as the rows do not tell the scale of the column: 482.50 in
  a NUMBER(7,2) column is 482.5 there.
- A FETCH which cuts a text sets SQLWARN0 and SQLWARN1 and the SQLSTATE 01004, as a FETCH into host variables does, and WHENEVER SQLWARNING acts.
  - "This flag is set if a truncated column value was assigned to an output host variable" (10.2, 8-9; Table 8-4 on 8-23).
  - Where SELDI has no address, the rules of a host variable without an indicator hold: with MODE=ORACLE it is refused, as 4-20 has an error and 5-5 none; with DBMS=V7 or V8 it is cut with the warning (7-4), but refused with `FOR :n` and the release 8.0 (8.0.5, 10-6).
  - A NUMBER is not cut for its buffer of characters. "If the host variable is too short for the number, scientific notation is used" (12.2, 4-8), so 123456789 in 6 bytes is 1.2E08; where the guides do not show the form, the FETCH is refused.
  - Tests: `oracle_method_4_cut_text_warns_8_8_8_9_4_20` (run and Java); with a database `tests/oracle/method4ind.cbl`, and in JA16SJIS `tests/oracle-sjis/method4ind-82a0.cbl`.
- The indicators at the addresses in SELDI/BNDDI are 2-byte integers, `PIC S9(4) COMP`, or COMP-5 on a byte-swapped platform, for FETCH, OPEN and EXECUTE.
  - They are "data buffers that store indicator-variable values" (10.2, 11-8; 26, GUID-50504330), and "an indicator variable must be declared as a 2-byte integer" (5-3). Figure 11-1 (11-4), the host tables of 11-29 and Sample Program 10 (11-32, 11-33; 26, GUID-C057FFDB) declare them so.
  - The positive integer of a cut text is its length, and -2 above 32767. Both are inferred: 5-3 says them of an indicator variable, and chapter 11 names only -1, 0 and a positive integer.
  - The length is in bytes, inferred too. 5-3 has it "in characters, instead of bytes, for multibyte Globalization Support host variables", which are PIC N and PIC G (4-23), and dynamic SQL does not take those ("No Dynamic SQL", 4-29). So nothing here differs from 5-3: a `PIC X` buffer with double-byte text gets bytes, as a `PIC X` host variable of a static FETCH does.
  - With `FOR :n` of EXECUTE and FETCH, the element for the next row of item j is SELDVLN(j)/BNDDVLN(j) bytes after the one before it (11-29), and its indicator 2 bytes after the one before it: Pro\*C gives an array of `short` there (Pro\*C/C++ Programmer's Guide 19c, 15.6.19, GUID-94EB52EA).
  - With little-endian rules (Micro Focus) an indicator in a COMP, BINARY or COMP-4 item, or a group which begins with one, is the point `USQ053`, as a length field is, refused at every level at `CALL "SQLADR"` before the program runs. SQLLIB writes it in the order of the machine, so a length of 9 would show as 2304. "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (11-3). COMP-5 runs, and so does COMP with [COMP5=YES](procobol-options.md#procobol-comp5) or under `MAKESYN "COMP-5" = "COMP"` (19c, F.1.1, GUID-68A666E6): test `oracle_method_4_indicators_big_endian_usq053_11_3`.
  - An indicator which is a number of another size or format, or has no sign, such as `SEL-DI PIC S9(9) COMP` of the example on 11-18, is the point `USQ095`, refused at `CALL "SQLADR"` before the program runs ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)). What the CALL does not show, such as a `PIC X` area or an address set in another way, is not refused; 2 bytes are used there.
  - The 64-bit SQLDA, whose addresses are `PIC S9(18)` and which has SELDFILL1 and SELDFILL2 (26, Figure 11-1), works as the 32-bit one.
  - Tests: `oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8` and `oracle_method_4_indicators_of_other_sizes_usq095_11_18` (`crates/cobaltite-interp/tests/sql/cases.rs`, run and Java); with a database `tests/oracle/method4ind.cbl` and `method4for.cbl` (run, compiled and Java).
- The buffers of INTEGER (3) and the indicators are read and written in the byte order of the machine, which the rules tell (`run.byte-order`); without that rule the program is refused.
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (10.2, 11-3; 26, GUID-55C667BD), and Table 11-2 (11-12) has COMP5 for INTEGER there.
  - So with the rules of IBM (big-endian) COMP works as in Figure 11-1; with those of Micro Focus (little-endian) the buffers are COMP-5. A COMP buffer there holding 1 is read as 16777216, as SQLLIB would read it.
  - The type is not taken from the USAGE of the buffer: SQLADR gives only an address.
  - The fields of a COMP-5 SQLDA hold whatever fits their bytes, as those of COMP do, so the high bit which DESCRIBE sets in SELDVTYP for a column which allows NULL (11-8) fits there.
  - Pinned by `oracle_method_4_integer_byte_order` in `crates/cobaltite-interp/tests/sql/cases.rs`, which the Java runtime runs too, and with a database by `apps/cobaltite-cli/tests/oracle/method4mf.cbl`, `method4.cbl` with COMP-5 and the rules of Micro Focus.
- The length fields of VARCHAR (9), VARRAW (15), LONG VARCHAR (94) and LONG VARRAW (95) in such a buffer are read and written in the same byte order of the machine.
  - Note 2 of Table 11-2 (11-12): "Include the n-byte length field". Pro*COBOL declares it `PIC S9(4) COMP` (10.2, 4-21).
  - With `COMP-5=yes` the items which the precompiler generates are COMP-5, and with `COMP-5=no` "precompiled files generally do not run on Intel platforms" (Getting Started for Windows 10.2, 2-2). So SQLLIB reads the length field in the order of the machine.
  - With the rules of Micro Focus the length field therefore has to be COMP-5. A buffer of `CALL "SQLADR"` which is a group beginning with a COMP, BINARY or COMP-4 item of 2 or 4 bytes is refused before the program runs, whatever it holds: read byte-swapped, 256 would be 1, and the manual does not tell what happens with `COMP-5=no`. It is the point `USQ053`, as with EXEC SQL VAR, refused at every level (test `oracle_method_4_length_fields`, at the default level, `unguaranteed` and `measured`).
  - `PIC X(n) VARYING` makes its -LEN COMP without the option COMP5, so under those rules a VARYING item given to `CALL "SQLADR"` is refused in the same way. With [COMP5=YES](procobol-options.md#procobol-comp5) the -LEN and the COMP length fields are COMP-5, and such buffers run (test `comp5_converts_comp_items_a96113_04_2_2`).
  - EXEC SQL VAR has its length field in the same order; there a COMP length field with little-endian rules is the point `USQ053` (see "EXEC SQL VAR and ARRAYLEN of Pro*COBOL").
- A buffer of FLOAT (4) is COMP-1 or COMP-2 of the program (Table 11-2 on 11-12): hexadecimal with the rules of IBM, binary with those of Micro Focus (`run.floating-point`).
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system" (10.2, 11-14).
- Both are pinned by `oracle_method_4_length_fields` and `oracle_method_4_float` in `crates/cobaltite-interp/tests/sql/cases.rs`, and host variables of COMP-1 and COMP-2 outside Method 4 by `comp_1_and_comp_2_host_variables`. The Java runtime runs all three and gives the same bytes.
- Open: the fields of the SQLDA itself (SQLDNUM, SELDV, SELDVLN and the others) are read by their USAGE, so a COMP SQLDA also works with little-endian rules, although the same note of 11-3 asks for COMP5 there. Real SQLLIB on such a platform would probably misread it; no page says what it does, so here it is more forgiving than SQLLIB.
- OPEN or EXECUTE when the number of placeholders is not SQLDNUM is refused, as the manual does not tell
  what happens then.
- The names SELLN, SELTYP, SELPREC, SELSCL, SELNUL and SELNAM, which a short list of the fields of Method 4
  had, are in no SQLDA of Method 4 of the Programmer's Guide 8.0.5 to 26: SELTYP, SELPREC, SELLEN and SELNAME
  are items of ANSI dynamic SQL (10-6), and SELSCL and SELNUL do not occur at all.

<a id="procobol-descriptor-points"></a>

### The name cut and DESCRIBE above WITH MAX

A name of Oracle dynamic SQL Method 4 which is longer than its buffer is cut to MAX-VNAMEL bytes, and its table of lengths gets the number of complete characters of the name in the character set of NLS_LANG: `あ` of JA16SJIS into MAX-VNAMEL 10 gives 1 (Pro\*C/C++ Programmer's Guide 19, 15.3.8, 15.3.9; Pro\*COBOL Programmer's Guide 10.2, 11-9, 11-10). Whether CUR-VNAMEL of a cut name is the length of the cut name or of the whole name is the point `USQ160`: the program stops at the DESCRIBE where it reads that table after it, and with `--unspecified USQ160=unguaranteed` it gets the complete characters of the stored cut prefix, with a warning. A DESCRIBE INPUT or OUTPUT of more items than WITH MAX (Pro\*COBOL with `--precompiler-option DYNAMIC=ANSI` for its descriptor) is the point `USQ161`: the program stops at the DESCRIBE by default; with `--unspecified USQ161=unguaranteed` COUNT is minus the number of items, SQLCODE 0 and SQLSTATE 00000, with no items, and a FETCH into that descriptor stores nothing.

The reads of CUR-VNAMEL which count are those of a statement, of an end of a block, or of a host variable of an EXEC SQL statement whose bytes cover the field: a PL/SQL block (with or without `<< label >>` labels) in an expression or a call argument, a cursor variable of CLOSE or FETCH, a text host of PREPARE or EXECUTE IMMEDIATE, a context, an AT host of a statement or of the declared cursor, a descriptor name host, and the declared hosts of a cursor at OPEN when the hosts of USING apart from the FOR host are empty. A block which only gives the host variable a value (`:WS-N := 1`), a GET DESCRIPTOR target, ALLOCATE and LOB READ into the host variable do not count. A labeled block of PL/SQL is a block as any other, also at a database where it is sent as an unlabeled one is, and the rows of a labeled block in SQLERRD(3) after EXECUTE IMMEDIATE or PREPARE and EXECUTE are 1.

```cobol
01 DISP PIC -(8)9.
01 BNDDSC.
    05 SQLDNUM PIC S9(9) COMP.
    05 SQLDFND PIC S9(9) COMP.
    05 BNDDVAR OCCURS 1 TIMES.
       10 BNDDV PIC S9(9) COMP.
       10 BNDDFMT PIC S9(9) COMP.
       10 BNDDVLN PIC S9(9) COMP.
       10 BNDDFMTL PIC S9(4) COMP.
       10 BNDDVTYP PIC S9(4) COMP.
       10 BNDDI PIC S9(9) COMP.
       10 BNDDH-VNAME PIC S9(9) COMP.
       10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDI-VNAME PIC S9(9) COMP.
       10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDFCLP PIC S9(9) COMP.
       10 BNDDFCRCP PIC S9(9) COMP.
01 XBNDDV. 05 BND-DV PIC X(10).
01 XBNDDHVNAME. 05 BND-DH-VNAME PIC X(10).
01 XBNDDIVNAME. 05 BND-DI-VNAME PIC X(10).
01 WS-ALIAS REDEFINES BNDDSC.
    05 FILLER PIC X(34).
    05 WS-N PIC S9(9) COMP.
01 DYN-STATEMENT PIC X(80) VALUE
    "SELECT ENAME FROM EMP WHERE COMM < :DEPARTMENT".
01 CNT PIC S9(9) COMP VALUE 77.
PROCEDURE DIVISION.
    MOVE 1 TO SQLDNUM IN BNDDSC.
    MOVE SPACES TO BND-DV BND-DH-VNAME BND-DI-VNAME.
    MOVE 5 TO BNDDH-MAX-VNAMEL(1).
    MOVE 5 TO BNDDI-MAX-VNAMEL(1).
    CALL "SQLADR" USING BND-DH-VNAME BNDDH-VNAME(1).
    EXEC SQL PREPARE SQLSTMT FROM :DYN-STATEMENT END-EXEC.
    EXEC SQL DESCRIBE BIND VARIABLES FOR SQLSTMT INTO BNDDSC END-EXEC.
    MOVE SQLDFND IN BNDDSC TO DISP.
    DISPLAY "DFND " DISP.
    DISPLAY "NAME [" BND-DH-VNAME "]".
    MOVE BNDDH-CUR-VNAMEL(1) TO DISP.
    DISPLAY "CUR " DISP.
    EXEC SQL EXECUTE <<LBL>> BEGIN :WS-N := 1; END; END-EXEC.
    EXEC SQL ALLOCATE DESCRIPTOR 'out' WITH MAX 2 END-EXEC.
    EXEC SQL PREPARE S FROM 'SELECT A, B, C FROM T' END-EXEC.
    EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'out' END-EXEC.
    EXEC SQL GET DESCRIPTOR 'out' :CNT = COUNT END-EXEC.
    MOVE CNT TO DISP.
    DISPLAY "COUNT " DISP.
    STOP RUN.
```

The answers of a description of the input for it:

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = 'EXECUTE <<LBL>> BEGIN :WS-N := 1; END'
sqlcode = 0
sets = { WS-N = 1 }

[[sql]]
statement = 'DESCRIBE OUTPUT S ...'
columns = [{ name = 'A', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'B', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'C', oracle-type = 1, oracle-length = 10, nullable = 1 }]
```

With `--unspecified USQ160=unguaranteed USQ161=unguaranteed` the program runs and shows `DFND` 1, `NAME [DEPAR     ]`, `CUR` 5 and `COUNT` -3; with the default it stops at the DESCRIBE of the cut name which it reads, or at the DESCRIBE OUTPUT above WITH MAX. See [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql).

## WHENEVER of Pro*COBOL

The scope of a `WHENEVER` is positional: it holds to the end of the source file, also for the SQL
statements of the program units after the one it is in, until another `WHENEVER` for the same
condition replaces it (G 8-15, E-69). Its action is put at the statement, so the paragraph its label
names is one of the program with the statement; with none of that name there, it is not defined. A name
which is not defined is refused before the run, where a statement in the scope uses it: `DO PERFORM`
puts a PERFORM after each statement in the scope (Pro*COBOL Programmer's Guide 12.2, 8-14), with "the
usual rules for PERFORMing a paragraph" (8-15), and an action which names what is not in the program
unit is an error "at compile or run time" (8-17); the guides and the Error Messages do not have a
message of the precompiler for it, so it is the compiler which reports it. Without a statement in the
scope there is no PERFORM, and nothing is refused.

A `DO PERFORM` or `GOTO` whose paragraph the program does not have stays refused before the run, and the message says why and what to do: define the section or paragraph. There is no option to defer the refusal to the moment the action would fire, as no compiler accepts such a program.

- Pro\*COBOL generates a plain PERFORM there, to which "the usual rules for PERFORMing a paragraph or section apply" (Programmer's Guide 26, GUID-CA276F71; 19c 8.3.9.1, 8-15); `GOTO` "branches to the specified paragraph or section" (GUID-3BA38460; 19c 8.3.8.9, 8-14).
- The COBOL compiler refuses an undeclared procedure name as COBCH0348 (Visual COBOL 12.0 Messages, ovb1742952362934; SE 4.0 SP2 emsynt 0348). A serious error is one for which "the compiler will not generate code unless corrected" (SE 4.0 SP2 emsynt), and CHANGE-MESSAGE cannot lower a serious error unless a directive raised it to serious (Object COBOL Developer Suite 4.2 and SE 4.0 SP2, cyadir.htm, CHANGE-MESSAGE).
- A deferred refusal for test doubles was considered and rejected (user): it is not what the compiler accepts, and no manual grounds it.
- `cobaltite check` reports it before any run, as an error with the ID `check.names.no-procedure` and the same text, at the label of the WHENEVER (a warning, with a note, when text of the program was not understood). The interpreter, Java and native code share the refusal: it comes from the lowering they all use. Tests: `whenever_of_pro_cobol`, `check_a_whenever_of_pro_cobol_without_its_paragraph`. Search record: [evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever).

## A subquery as the table of Pro*COBOL

The table of INSERT, UPDATE and DELETE can be a subquery (G E-23, E-40, E-64), whose rows are those of its base table, as with a view.

The SQL Language Reference 23 (CREATE VIEW, "Notes on Updatable Views", and DELETE) lets the rows of a view be changed only through INSTEAD OF triggers, which a subquery does not have, if its query has:

- a set operator, DISTINCT, an aggregate or analytic function;
- a GROUP BY, ORDER BY, CONNECT BY or START WITH clause;
- a subquery in its list of columns.

The subquery of these statements cannot have ORDER BY at all (DELETE). The database refuses such a statement, so its answer must be an error (a negative SQLCODE); one with another SQLCODE is an error of the description.

- HAVING counts as GROUP BY does, as its rows are groups.
- The aggregate functions are those of the list in that manual ("Aggregate Functions"), with an analytic one known by `OVER`.
- A query in `FROM` is looked at as well.

For these the answer tells what happens, as it depends on the database: what the rows of a join, of other functions (the database may have aggregates of the user) and of expressions come to. That is on which tables are key-preserved (CREATE VIEW, and ORA-01752 of DELETE), which functions are aggregates, and what an UPDATE which refers to an expression does, of which the manual says only that it cannot "update base table rows". The Oracle Database Administrator's Guide 19c, 24.1.5 ("DML Statements and Join Views"), gives the same rules with ORA-01779 for UPDATE and ORA-01776 for INSERT, and the SQL Language Reference 26 ("Using Subqueries") says that a subquery may stand in place of a table in `INSERT`, `UPDATE` and `DELETE`. So a subquery over more than one table is not refused, by its answer or by the database.

A subquery with a `FOR UPDATE` or `FOR READ ONLY` clause, or with what is not parsed in it, such as a MODEL clause or `WITH READ ONLY`, is one of which the manual does not tell whether its rows can be changed. Without a database the statement is refused when it is executed.

- Of `FOR UPDATE` the SQL Language Reference 23 (SELECT) says only that it is "in general not supported on views", and that it can succeed where the optimizer merges the view.
- Only the database of [`[database]`](databases.md#a-database-for-procobol) decides it, and an answer cannot stand for it.
- Oracle Database Free 23 gave ORA-00907 to `FOR UPDATE` and `FOR READ ONLY` there, ORA-42399 to `WITH READ ONLY` and ORA-01732 to MODEL (apps/cobaltite-cli/tests/oracle/subquery.cbl).

## What statements and directives of Pro*COBOL do here

These statements and directives are executed as the Pro\*COBOL 10.2 Programmer's Guide ("G") says. Each was checked against the 10.2 and 10.1 Guides, the Pro\*COBOL 1.8 Supplement and the Precompilers 1.8 Programmer's Guide where they say more, and each has a test.

| Statement or directive | What it does here | Pages | Tests |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | Left out where it only tells how the precompiler works; refuses the program where it changes what the program does, in any division ([options](procobol-options.md#options-of-procobol)) | G 14-5 to 14-7 | `oracle_options`, `options_of_pro_cobol_in_strict_mode` |
| `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE`, `ENDIF` on a line of their own | Directives. CMS, MVS, UNIX and VMS, which Pro\*COBOL may define itself, refuse the program unless `--define` defines them; other symbols count as not defined, with a remark. Which symbols a Pro\*COBOL defines is not known beyond these four | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | A VARCHAR, also as the text of a dynamic statement | | `varying_of_pro_cobol` |
| NULL without an indicator | SQLCODE -1405 and SQLSTATE 22002, and no more rows are put; SQLERRD(3) is not known (`USQ032`), which stops a program that looks at it, but not one that only moves or passes [the SQLCA as a whole](#the-sqlca-as-a-whole); SQLERRMC as in [options](procobol-options.md#options-of-procobol) | G 14-30, 7-4, 7-7, 8-9 | `null_without_indicator`, `defaults_of_pro_cobol` |
| `ROLLBACK TO sp`, with or without SAVEPOINT; `ROLLBACK FORCE` | End no cursor | G E-56, E-57 | `defaults_of_pro_cobol`, `rollback_force_of_pro_cobol` |
| `COMMIT`, `ROLLBACK` | End only the cursors which are FOR UPDATE, or of CURRENT OF anywhere in the source, with CLOSE_ON_COMMIT=NO; with YES all without WITH HOLD. A FETCH of one FOR UPDATE then needs an answer, as the database gives its Fetch out of Sequence error (G 3-16); a FETCH of the others is the point `USQ077`, and a CLOSE of any of them is settled (below). From 11.2 on ROLLBACK also ends those WITH HOLD, unless CWH_SQL99=NO. With MODE=ANSI14 or ISO14 and no CLOSE_ON_COMMIT the pages disagree whether the others end: the next OPEN, FETCH or CLOSE of such a cursor is the point `USQ080`, refused by default | G 3-11, 3-12, 5-11, 14-11; 11.2, What's New xxvii; 26, E.14; 26, 3.6, 3.7 against Table 14-1, 14.8.6 | `defaults_of_pro_cobol`, `cursors_after_commit`, `cwh_sql99_rollback_closes_held_cursor`, `cursor_after_commit_with_mode_ansi14_usq080` |
| `COMMIT ... RELEASE`, `ROLLBACK ... RELEASE`, then `CONNECT` | Free the cursors open at that database (AT) in that runtime context, and the statements prepared at it. Until OPEN or PREPARE again, FETCH and CLOSE of such a cursor, EXECUTE and DESCRIBE of such a statement and OPEN of a cursor for it are refused before they are sent, at every level, with the answers as with the database: no page says what they give. Before CONNECT they are the point `USQ067` | G 3-11, 3-12, 9-10 | `cursors_and_statements_after_release_3_11_9_10` |
| `CLOSE` of a closed cursor | A cursor which CLOSE, COMMIT or ROLLBACK closed: 0 with MODE=ORACLE or ANSI13, SQL-02114 (SQLCODE -2114, SQLSTATE 24000) with MODE=ANSI or ANSI14, without the answers or the database; after COMMIT or ROLLBACK it closes the statement at the database too, and the cursor then counts as closed by CLOSE. CLOSE of a cursor never opened, or whose OPEN failed, is the point `USQ077` (below); with MODE=ANSI or ANSI14 it is refused at every level | G 14-22, Table 8-4 on 8-24; Error Messages 19, 154-2 (SQL-02114); Precompilers 1.8, Table 6-4 | `statements_on_a_closed_cursor_usq077_5_11_e_10`, `statements_on_a_closed_cursor_usq077`, `open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| `FETCH` of a cursor which is not open | Never opened, its last OPEN failed (also where it was open before), closed by CLOSE, or ended by COMMIT or ROLLBACK as above: refused before anything goes to the answers or the database, the point `USQ077`, as a program cannot fetch from a closed cursor but no page says what the FETCH gives. With `USQ077=unguaranteed` it goes on as before: with the database it ends with ORA-01001 "invalid cursor", which Cobaltite gives; with the answers their answer is taken. Not the point: a cursor FOR UPDATE ended by COMMIT (G 3-16), and one which REQUEST BEGIN or END may have ended | G 5-11, E-10, 3-16; Error Messages 19, 72-13 | `statements_on_a_closed_cursor_usq077_5_11_e_10`, `statements_on_a_closed_cursor_usq077` |
| ALTER, ANALYZE, ASSOCIATE and DISASSOCIATE STATISTICS, AUDIT, COMMENT, CREATE, DROP, FLASHBACK, GRANT, NOAUDIT, PURGE, RENAME, REVOKE, TRUNCATE, also by EXECUTE IMMEDIATE | End cursors as COMMIT does, also when they fail | G 3-11, E-57, Table 2-1; SQL Language Reference 19 and 23, chapter 10 | `the_statements_which_commit_by_themselves_2_1_3_11`, `defaults_of_pro_cobol` |
| ALTER SESSION, ALTER SYSTEM, SET ROLE, EXPLAIN PLAN; CREATE PRIVATE TEMPORARY TABLE without ON COMMIT PRESERVE DEFINITION; DROP TABLE and TRUNCATE TABLE of a private temporary table | Do not commit: cursors and LOB locators stay as they are. For DROP and TRUNCATE a private temporary table is one whose name begins with `ORA$PTT_`, the default of PRIVATE_TEMP_TABLE_PREFIX. With another prefix the two count as statements which commit: a FETCH of a cursor FOR UPDATE after them is refused, and so are they themselves while a LOB is open | G Table 2-1, "To control sessions"; SQL Language Reference 19, chapter 10, CREATE TABLE, DROP TABLE and TRUNCATE TABLE | `the_statements_which_commit_by_themselves_2_1_3_11` |
| `OPEN` of an open cursor | Opens it again with MODE=ORACLE; at another connection than the one where it is open it is SQL-02122 with MODE=ORACLE and refused with the other modes, until `CLOSE` ([PREPARE](databases.md#prepare)). With MODE=ANSI, ANSI14 or ANSI13 it is SQL-02117 (SQLCODE -2117, SQLSTATE 24000), without the answers or the database, and the cursor stays open where it was. With these modes an OPEN of a cursor which REQUEST BEGIN or END may have closed is refused at every level, as no page says whether it is still open, unless a COMMIT or ROLLBACK after it closed the cursor as the options have it | G 14-22, 5-11, Table 8-4 on 8-24; Error Messages 19, 154-3 (SQL-02117); Precompilers 1.8, Table 6-4 | `open_of_an_open_cursor_sql_02117_table_6_4`, `defaults_of_pro_cobol`, `precompiler_options`, `open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| The end of the rows | SQLCODE +1403 with `--sql oracle`, or as END_OF_FETCH says, unless the description says `not-found` | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | 1 or 0 after SELECT INTO; the running total after FETCH; not known [after an error](#sqlerrd3-after-an-error) (`USQ118`) | G 8-6, 8-9 | `defaults_of_pro_cobol`, `rows_processed_after_a_failure_are_undefined_8_9_usq118` |
| `SQLERRD(1)`, `(2)`, `(4)`, `(6)` | Reserved for future use: a program which looks at one, or at SQLERRD with a subscript which is not a number, is refused before it runs (`USQ057`); with `USQ057=unguaranteed` each statement leaves 0 in them. Giving one a value and moving the whole SQLCA are not refused | 19 and 23, 8.3.4.5, p. 8-9 | `sqlerrd_reserved_for_future_use_usq057` |
| `SQLERRD(5)` | The offset of a parse error. 0 after a statement which Oracle parses and which ends without an error; after an error the `parse-offset` of the answer, or the offset which the database gives where the text went as the program has it. Where the guide leaves it open (CONNECT, FETCH, COMMIT, CLOSE and the like, which it does not say Oracle parses; an offset in a text with bind variables; an error without an offset), it is not known after the statement, and the program ends where it looks at it, also in a copy of [the SQLCA as a whole](#the-sqlca-as-a-whole) (`USQ076`); with `USQ076=unguaranteed` the offset of the database, or 0 | 19, 8.3.3.4, p. 8-7, 8-8; 10.2, 8-20 | `sqlerrd5_parse_error_offset_8_3_3_4_usq076`, `parse_error_offset_in_sqlerrd5_8_3_3_4` (Oracle) |
| `MINUS`, `START WITH`, `CONNECT BY`; `LOCK TABLE` of one or more tables | Parsed and executed | G E-60, 3-17 | `start_with`, `sql_of_oracle`, `oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | Its text may be without quotes, or a host variable without its colon | G E-32, 10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`, `DO CALL ... USING`, `STOP`, `NOTFOUND` | As the Guide says ([WHENEVER](#whenever-of-procobol)) | G E-68, 8-11 to 8-13 | `whenever_of_pro_cobol` |
| `RETURNING ... INTO` of INSERT, UPDATE and DELETE | Gives a row back as `SELECT ... INTO` does, and is NOT FOUND without one | G 5-7, E-23, E-40, E-64, 8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | For a prepared statement which `OPEN` executes: how many elements of the tables of `USING` are processed. Refused for a query ([groups and FOR](#procobol-groups-and-for)) | G 7-12, E-51, E-52, 9-21 | `for_of_pro_cobol_7_12_7_13_e_30_e_42`, `open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | Receives the value which the function returns, with its indicator | G E-9, 6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`, `COMMIT ... FORCE` | COMMENT ends the current transaction as `COMMIT` does; FORCE commits only the in-doubt transaction and leaves the current one ([COMMIT](#commit-of-procobol)) | G E-11, 3-17 | `commit_of_pro_cobol` |
| `PARTITION (p)` of the table of INSERT, UPDATE and DELETE | Changes the rows of that partition of the table | G E-23, E-40, E-64 | `partition_of_pro_cobol` |
| A name of its own for the table of INSERT, `INSERT INTO t e (e.a) VALUES ...` | Goes to the database as it is, also with `PARTITION`, a subquery, a query, `RETURNING` and in a block of PL/SQL. Not in `INSERT ALL` and `INSERT FIRST`, nor after `AS`: with a host variable refused before the program runs, without one the database gives its error. Without Pro\*COBOL the name itself is refused in the same way: with a host variable before the program runs, without one the text goes to the database | `t_alias` of `insert_into_clause::=` and "Restriction on Table Aliases" (INSERT, SQL Language Reference 26, chapter 18) | `a_name_for_the_table_of_insert`, `no_name_for_the_tables_of_a_multitable_insert`, `a_name_for_the_table_of_insert_t0622` (Oracle, Java) |
| `INSERT INTO t SET a = :x, ...`, also with a parenthesis for each row; more than one row in `VALUES`; `BY NAME` and `BY POSITION` before the query | Goes to the database as it is, which has to be 23ai or later. With host tables it is executed for each element, and `SQLERRD(3)` counts each row; with a scalar beside a table only the first element is used, as in `VALUES` (G 7-10). Not supported yet without Pro\*COBOL: one with a host variable is then refused before the program runs | INSERT, SQL Language Reference 23ai, chapter 18, pages 70, 78, 79 | `set_by_name_and_rows_of_insert`, `set_by_name_and_rows_of_insert_23` (run, Java), `set_by_name_and_rows_of_insert_t0627` (Oracle, Java) |
| A subquery as the table of INSERT, UPDATE and DELETE | Changes the rows of its base table as that of a view ([subquery](#a-subquery-as-the-table-of-procobol)) | G E-23, E-40, E-64 | `subquery_as_the_table` |
| A database link after a table or a procedure | Told apart from its name ([finding dynamic SQL](README.md#finding-dynamic-sql)) | | `database_links` |

### Passwords in statements

A password in a statement of Oracle, SQL Server or Db2 is shown as `***`: in messages, those of `cobaltite format` among them, in the record of the statements (`run --json`, `cobaltite sql`), in `cobaltite ir` and `cobaltite unknown`, in the graph of `cobaltite analyze` and in the comments of the Java translation. The database gets the statement as it is, the answers of a description are for the text as it is, and the translated program holds the password, as the source does. For this statement `cobaltite ir` prints the line below it:

```cobol
           EXEC SQL CREATE LOGIN L WITH PASSWORD = 'Secret9' END-EXEC.
```

```text
sql CREATE LOGIN L WITH PASSWORD = '***'
```

The setting `kind` of the database does not matter: every statement is read for the passwords of all three.

- Oracle: the statements are those of the SQL Language Reference 26 with a password (chapters 10 to 19): `IDENTIFIED BY` of `CREATE` and `ALTER` of `USER`, `ROLE`, `DATABASE LINK` and `PLUGGABLE DATABASE`, of `CREATE DATABASE`, `SET ROLE`, `GRANT`, `ALTER SYSTEM` and the encryption of a column; `REPLACE` of `ALTER USER`; the passwords and secrets of `ADMINISTER KEY MANAGEMENT`; and the transport secret of a pluggable database.
- SQL Server, by the Transact-SQL reference:
  - the value after `PASSWORD =`, `OLD_PASSWORD =`, `NEW_PASSWORD =`, `MEDIAPASSWORD =`, `SECRET =`, `KEY_SOURCE =` and `IDENTITY_VALUE =`, a hash too: `CREATE` and `ALTER` of `LOGIN`, `USER`, `APPLICATION ROLE`, `CREDENTIAL`, certificates and keys, `OPEN`, `BACKUP` and `RESTORE` of keys, `ADD SIGNATURE`, `COPY INTO`, `RESTORE`;
  - what is given to `PWDENCRYPT`, `PWDCOMPARE`, `ENCRYPTBYPASSPHRASE`, `DECRYPTBYPASSPHRASE`, `CERTPRIVATEKEY`, of the functions which sign or decrypt with a certificate or an asymmetric key, and of `OPENROWSET` and `OPENDATASOURCE`;
  - the parameters of the system stored procedures, as `sp_addlogin`, `sp_password`, `sp_setapprole` and `sp_addlinkedsrvlogin`, by their place or name; and any parameter with `passw`, `pwd`, `passphrase` or `secret` in its name, also of a procedure of your own.
- Db2, by the SQL References of 11.5 and of Db2 12 for z/OS: `SET ENCRYPTION PASSWORD`; what is given to `ENCRYPT`, `ENCRYPT_TDES` and `DECRYPT_...`; `REMOTE_PASSWORD` of a user mapping; `PASSWORD` and `CONNECTSTRING` of `CREATE SERVER`; the secret key of an external table; the password of `ADMIN_JOB_SUBMIT` and other procedures of Db2. The hint of `SET ENCRYPTION PASSWORD` (`WITH HINT`) is shown.
- It is so too where the statement is in a literal of `EXECUTE IMMEDIATE`, `PREPARE`, a block or `EXEC ('...')`, or in a host variable.
- **Where nothing tells which value is the password, every literal of the whole text and every value of its host variables is hidden**, whatever statement, procedure or function has it:
  - if a literal or the value of a host variable has a clause with a password: `EXEC MINE 'ALTER LOGIN L WITH PASSWORD = @P', 'Secret9'`; so has a connection string with `PWD=`;
  - if one of the functions or procedures above is in it, or a procedure `sp_...` or `xp_...` which Cobaltite does not know as one without a password, also one of your own with such a name;
  - if a variable of Transact-SQL has such a name (`DECLARE @PWD NVARCHAR(50) = 'Secret9'`);
  - if a literal is only the name of such a function or procedure: `EXEC P 'sp_addlogin', 'L', 'Secret9'`;
  - if it executes a text or a procedure which is not known: `EXEC (@S)`, `EXEC @P 'a'`, `EXECUTE IMMEDIATE S USING 'a'`.
  The arguments of a procedure are hidden without quotes and in brackets too: `EXEC sp_addlogin L, Secret9`.
- The password of a URL is hidden in every literal and value: `http://U:Secret9@H/P` is shown as `http://U:***@H/P`. If the URL is put together from several literals or values, all of them are hidden.
- The values which `EXECUTE` or `OPEN` gives to a dynamic statement, by `USING`, a descriptor or an SQLDA, are all hidden if that statement has to do with a password, or if only a part of its text is known.
- The value of a column with such a name, as `PASSWORD` or `SECRET`, is shown if the whole text is one plain `SELECT`, `INSERT`, `UPDATE` or `DELETE`, or the query of `DECLARE CURSOR` or `OPEN ... FOR`, and nothing of the list above is in it: `SELECT A FROM T WHERE PASSWORD = 'x'`.
- So a value can be hidden which is no password: that of such a column in a block, a trigger, a view, `CHECK`, `CREATE INDEX ... WHERE`, `MERGE` or a query behind `WITH`, or beside a column named as another statement (`BACKUP`, `CALL`); the data beside the password of `ENCRYPT`; and what stands beside a literal as `'PASSWORD = 1'` or `'identified by name'`. The word alone (`'PASSWORD CHANGED'`) hides nothing.
- Shown as it is, as nothing in the same text tells of a password:
  - a variable of PL/SQL or of SQL PL of Db2: `PW VARCHAR2(30) := 'Secret9'`;
  - `DBMS_SQL.BIND_VARIABLE(C, ':P', 'Secret9')` in another block than the text of the statement;
  - a comment within a literal or in the value of a host variable: `EXECUTE IMMEDIATE 'ALTER USER A /* IDENTIFIED BY p */ PROFILE P'`. A comment of the statement itself is in none of these outputs but the Java class;
  - a literal beside a host variable whose value has the clause, where the text is shown without the values, as in `cobaltite ir`, the graph and the record of a `FETCH`: `EXEC MINE :A, 'Secret9'`.
- A `MOVE` or `VALUE` of the program with a password is shown as it is, and `cobaltite parse` and `query` give the source as it is written, as the HTML report of the coverage does. The Java translation keeps the comments of the program: in those a password of a whole `EXEC SQL ... END-EXEC` is hidden, and else one in quotes, that of a `CONNECT` too, or in a URL. A comment line within a statement (`*`, `D`, `*>`, `--`) is `***` as a whole, if the statement has to do with a password.
- Not hidden yet: what only the references of PostgreSQL, MySQL and Db2 for i have, as they were not read for it.
- `CONNECT`: see [OpenESQL](openesql.md).
- Who is affected: a program which looks for a password in these outputs finds `***`. The description of the input needs the password as the program has it, so an answer copied from the output of `cobaltite sql` or from a message does not fit until `***` is replaced by it.

Tests: `passwords_of_statements_of_oracle_are_not_shown` (run, Java), `passwords_of_statements_of_oracle_are_not_in_the_graph`, `commands_show_no_password`, `comments_have_no_password_of_statements_of_oracle`, `each_statement_of_oracle_hides_its_password`, `passwords_of_statements_of_sql_server_and_db2_are_not_shown` (run, Java), `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`, `commands_show_no_password_of_sql_server_and_db2`, `comments_have_no_password_of_statements_of_sql_server_and_db2`, `each_statement_of_sql_server_and_db2_hides_its_password`, `passwords_of_sql_server_and_db2_and_what_is_none`, `values_given_to_a_statement_with_a_password_are_not_shown`, `a_password_which_copy_or_replace_brings_is_not_shown`, `comment_lines_within_a_statement_show_no_password`, `passwords_are_hidden_as_in_rust` (Java).

## Statements of Pro*COBOL which are refused

These are refused, with the reason, because the manuals do not say what they do. "G" is the
Pro\*COBOL 10.2 Programmer's Guide.

- `WHENEVER ... DO CALL` of a name without quotes. The manual says only that the name "may have to be
  in double quotes" (G 8-13), and its example has them. The Programmer's Guide of 8.1.5 to 26 has the
  same sentence and example (8.0.5 has no DO CALL); the Japanese guides of 11.1 and 26 have the same
  ("二重引用符で囲むことが必要な場合があります"); the Release Notes of 12.1 to 23, the Getting Started
  guides and the Pro\*COBOL 1.8 Supplement do not mention it, and in the Precompilers 1.8 Programmer's
  Guide DO CALL is for FORTRAN. Checked again on docs.oracle.com: the Pro\*COBOL
  Programmer's Guide of 26ai, 21c, 19c, 12c, 11.2 and 9.2 has the same sentence (Error Handling and
  Diagnostics; 26ai, Embedded SQL Statements and Precompiler Directives: "The subprogram to be
  executed. It may have to be inside quotes"); the Pro\*FORTRAN Supplement 21c has `EXEC SQL WHENEVER
  <condition> DO CALL <subroutine_name>` with names of FORTRAN subroutines; Pro\*C/C++ has no DO CALL.
  None says what a name without quotes is in COBOL.
- Tables of host variables in `RETURNING ... INTO`. The manual does not tell how they are used (G 5-7,
  E-23, E-40, E-64), nor do its versions of 8.1.5 to 26 (8.0.5 has no RETURNING), the FOR clause and
  the chapter on host tables (G 7-12; also the Japanese guide of 26), or the tables of ANSI dynamic
  SQL, whose `INTO DESCRIPTOR` of EXECUTE implements RETURNING ("Using Tables for Bulk Operations",
  26). The SQL Language Reference of 19, 23 and 26 says only that with several rows the values go "in
  bind arrays". Checked again on docs.oracle.com: the Pro\*COBOL Programmer's Guide 26ai
  has the same words for the DML Returning Clause (Embedded SQL), and its chapter Host Tables lists
  host tables only as "input variables in the INSERT, UPDATE, and DELETE statements and as output
  variables in the INTO clause of SELECT and FETCH statements", not mixed with scalars "in the VALUES,
  SET, INTO, or WHERE clause", with no word of RETURNING; the Pro\*C/C++ Programmer's Guide 26ai says
  the same of Host Arrays, and of the DML Returning Clause that "Support for DML statements with a DML
  returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL"; the SQL
  Language Reference 26ai repeats "in bind arrays" for INSERT, UPDATE and DELETE. The array interface
  for DML RETURNING is that of OCI (Oracle Call Interface Programmer's Guide, "Array Interface for DML
  RETURNING Statements in OCI"), not Pro\*COBOL. None tells how host tables are used in
  `RETURNING ... INTO`.
- A statement with `q'...'` or `nq'...'`, the literals of Oracle with a quote of their own, with or
  without `--strict`. No guide of Pro\*COBOL says how the precompiler reads them, and the tokens of
  COBOL split such a literal at each quote in it, so what follows it, up to `END-EXEC`, cannot be
  relied on. PL/SQL has them from 10.1 (2-6 of the PL/SQL User's Guide and Reference 10.1). Searched,
  without a find:
  - the Programmer's Guides of Pro\*COBOL 1.8 and 8.0.5 to 26 (PDF and HTML, English and Japanese),
    their Release Notes and Getting Started;
  - the Pro\*C/C++ Programmer's Guide 19;
  - for `q'[`, `q'{`, `q'(`, `q'<`, `q'!`, `nq'`, "quoting mechanism" and "alternative quoting".

  Only Q or NQ right before a string in apostrophes is looked at; the tokens of other dialects and
  other precompilers are as before (test `q_quotes_of_pro_cobol` of the interpreter). In the text of dynamic SQL, which the
  precompiler does not read, such a literal is taken as Oracle has it, up to its own delimiter and an apostrophe (SQL Language
  Reference 19, "Text Literals"; test `q_quotes_of_dynamic_sql_text_literals`, run and Java).
  With `plsql = "interpreter"` such a block is refused.

## REQUEST BEGIN, REQUEST END and BOOLEAN of Pro*COBOL

`REQUEST BEGIN` and `REQUEST END` of 23.6, with `AT` or without it, are answered by the description of
the input as other statements are (5.10 of the guide 26). `REQUEST END` rolls back a transaction which
is not committed, and `REQUEST BEGIN` replaces the connection by a new one if a planned maintenance was
notified or the connection does not answer. Whether that happens only the database knows: so after
`REQUEST END` the cursors which `ROLLBACK` may close may be closed, after `REQUEST BEGIN` all of them, and
a `FETCH` of them needs its own answer; a locator of a LOB of a table is no more known to be for it.
With a LOB open they stop, as `ROLLBACK` discards it (13-9). The ORACA does not get their text.

A BOOLEAN column of 23 is `true` or `false` in an answer. A `PIC 9` gets 1 or 0, a `PIC X` "a true or
false value" (5.4 of the guide 23; Table 4-3 has `PIC 9(1)` and `PIC X(5)`), which is `TRUE` or `FALSE`
with spaces after it, as a CAST of BOOLEAN to CHAR(n) gives it; a `PIC X` too short for it stops, as the
CAST is an error then (SQL Language Reference 23, Boolean Data Type). Other external datatypes of `VAR`
are refused for it, and so are descriptors, for which the guide tells BOOLEAN of C only (9.18). A host
variable of `EXEC SQL VAR ... IS BOOLEAN` gives TRUE for "TRUE", "true" and an integer other than 0, and
FALSE for "FALSE", "false" and 0; other values stop (4.1.2.24). Table 4-2 gives BOOLEAN no length and no
code, so `BOOLEAN(n)` and BOOLEAN in Method 4 are refused. In `with` of an answer `true` and `false` match
a text as the database takes it: the literals of Table 2-6 of the SQL Language Reference 23 (`true`,
`yes`, `on`, `1`, `t`, `y` and the others) in any case, and numbers.

## SQL99 in the SQL of Pro*COBOL

The SQL of a version of Pro\*COBOL is that of the SQL Reference of the same release. With `--strict` and
`--sql oracle:V` the 41 features of the appendix "Oracle and Standard SQL" of the SQL Language Reference
11.1 (Tables B-1 to B-6: Core SQL:2003 and the optional features of SQL/Foundation:2003) whose syntax is in
`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE` or the query of a cursor were checked in the SQL References
8.0 to 26 (`reference/oracle`). A form is reported for V before the first release whose SQL Reference has
it. From 11.1 on it is also reported without COMMON_PARSER=YES ("SQL99 Syntax Support", 2-8, and 14-13 of the
guide 11.1) if it is new in SQL99: in Table B-1 or B-2 of the SQL Reference 9.0.1 (Core SQL:1999, B-3 to
B-7), not in what the SQL References 8.0 and 8.1.5 say of SQL92 (Entry SQL, and Table B-1 of 8.1.5 on
B-2), and with a syntax of its own, not the call of a function. The test is `forms_of_sql99_of_pro_cobol`
of the parser; the pages of each form are in `crates/cobaltite-grammars/src/pro_cobol/forms.rs`.

| Feature | Form | First release | New in SQL99 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | no: SQL92 Transitional 7 |
| E071-03, F302 | `EXCEPT`, `INTERSECT ALL`, `MINUS ALL` | 20 | no |
| F051 | `DATE` and `TIMESTAMP` literals; `CURRENT_DATE`, `CURRENT_TIMESTAMP`, `LOCALTIMESTAMP` | 9.0 | yes |
| F052 | interval literals | 8.1.6 | no: not Core SQL:1999 |
| F201 | `CAST` to a built-in type (8.0 casts only to a collection type, 3-84) | 8.1.5 | yes |
| F221 | `DEFAULT` as a value of `INSERT` and `UPDATE` | 9.0 | yes |
| F261 | searched `CASE` 8.1.6; simple `CASE` 9.0; `NULLIF` and `COALESCE` 9.0 | 8.1.6, 9.0 | yes; `NULLIF` and `COALESCE` no, as calls of functions |
| F312 | `MERGE`; with one of `WHEN MATCHED` and `WHEN NOT MATCHED`, or with `DELETE`, 10.1 | 9.0, 10.1 | no |
| F411 | `AT TIME ZONE`, `AT LOCAL` | 9.0 | no |
| F421 | `N'text'` | 8.0.5 | no: SQL92 Intermediate 42 |
| F471 | a scalar subquery in `VALUES` 8.1.7, as an expression 9.0 | 8.1.7, 9.0 | yes |
| F571 | `IS TRUE`, `IS FALSE` | 23 | no |
| S111 | `ONLY` | 9.0 | no |
| S151 | `IS OF` | 9.0 | no |
| S161 | `TREAT` | 9.0 | no |
| T121, T122 | `WITH` | 9.0 | no |
| T431, T432 | `ROLLUP` and `CUBE` 8.1.5; `GROUPING SETS` 9.0 | 8.1.5, 9.0 | yes |
| T611 | `OVER` | 8.1.6 | yes |
| T612 | `WITHIN GROUP` 9.0; `WIDTH_BUCKET` 9.0 (T612.b in Table B-2 of 9.0.1) | 9.0 | `WITHIN GROUP` yes; `WIDTH_BUCKET` no, a function |

In no release, so reported in all: E021-06, `SUBSTRING (... FROM ...)` (only `SUBSTR`), and E021-11,
`POSITION (... IN ...)` (only `INSTR`): Table B-2 of 11.1, B-5, and the same in 9.0.1 to 26; E051-08, `AS`
before the alias of a table, in `FROM` and after the table of `UPDATE`, `DELETE` and `MERGE` (also the
exceptions of F312 and F591 in Table B-6): no `AS` before `t_alias` in `table_reference` of 8.0 to 26.

Also in no release, and reported in all: T151 and T152, `IS [NOT] DISTINCT FROM`, in every statement.

- It is not among the conditions of Table 6-1 (SQL Language Reference 26ai, page 3 of chapter 6), nor in any SQL Reference from 8.0 on ([search](../../evidence/sql.md#procobol-is-distinct-from-t0646)).
- Its `FROM` is not taken for a direct join of `UPDATE` or `DELETE`, or for the `FROM` of a query.
- OpenESQL passes the predicate on to the database, so nothing is reported there.
- Tests: `is_distinct_from_in_strict_mode`, `forms_of_sql99_of_pro_cobol`.

E121-17, `WITH HOLD` of `DECLARE CURSOR`, is of the precompiler, before `FOR`, so not of the body of the
cursor which COMMON_PARSER has: it is reported before 8.0.5 ("Starting with Pro\*COBOL 8.0", 8-5 of the
guide 8.0.5; no `HOLD` in the Precompilers 1.8), with the statements (test `versions_of_pro_cobol`).

The joins, F041, F401, F402 (`USING`) and F403 (the partitioned outer join, `PARTITION BY` in a join, of 10.1:
"What's New", p. xxxvi, and 19-4 of its SQL Reference), are reported as the joins of SQL99 (note ¹⁵ of
compatibility.md): before 11.1, which is after 10.1, and from it without COMMON_PARSER=YES.

Not reported, as the Oracle8 SQL Reference 8.0 has them already, or they have no syntax of their own:

- T641, `SET (column, ...) = (subquery)` of `UPDATE` (diagram, 4-543).
- F591, a subquery in `FROM` (4-532).
- F281, `LIKE` with a pattern which is a value, and `ESCAPE` (3-8).
- T631, `IN` of a list of one: `expr_list` (3-91).
- T441 and T621: `ABS`, `CEIL`, `EXP`, `FLOOR`, `LN`, `MOD`, `POWER`, `SQRT` (3-18 to 3-24); the
  `WIDTH_BUCKET` of T621 in SQL:2003 is T612.b in 9.0.1, above.
- F831, `FOR UPDATE` with `ORDER BY`: "FOR UPDATE Clause" (4-503) lists what it "cannot be used with", and
  `ORDER BY` is not among them. Silence only, so not reported.
- F441, F442 and F801, the set functions of an expression, with `DISTINCT` and with outer references;
  F481, `IS NULL` (SQL92 Intermediate 48 in Table B-1 of 8.1.5); F561, full value expressions; F555, the
  fractions of seconds, only in the datetime types and literals of 9.0, reported as F051 and in
  `DECLARE TABLE`: none has a syntax of its own.
- E021-04 and E021-05, `CHARACTER_LENGTH` and `OCTET_LENGTH`, which Oracle has as `LENGTH` and `LENGTHB`
  (Table B-2 of 9.0.1 and 11.1): a call of a function, which may be one of the user.

## Tables of FROM with host variables

The tables of `FROM` can have host variables in them; the statement goes to the database as the program has it, in `run` and in Java. The syntax is `table_reference::=` and `join_clause::=` of SELECT (SQL Language Reference 26, pages 47 to 53 of chapter 19).

- Joins: `JOIN` in all its forms, `NATURAL JOIN` also after a name of the table, `CROSS APPLY`, `OUTER APPLY`, `JOIN TO ONE (...)`, and `PARTITION BY` of an outer join.
- Tables: a query, `LATERAL (query)`, `TABLE (...)` with or without `(+)`, `THE (query)`, a table function, `(VALUES ...)`, `XMLTABLE`, `JSON_TABLE`, `ONLY (...)`, `CONTAINERS (...)`, `SHARDS (...)` and `HIERARCHIES (...)`.
- After a table: `PARTITION` and `SUBPARTITION` (also with `FOR`), `SAMPLE`, `AS OF`, `VERSIONS`, `PIVOT` and `UNPIVOT`.
- `NATURAL`, `OUTER`, `LATERAL` and `APPLY` are not reserved words of Oracle: each stays a name where the join or the query does not follow.
- `MATCH_RECOGNIZE (...)` after a table or query, with all clauses of `row_pattern_clause::=` (pages 60 to 64). A host variable can be in `DEFINE`, whose conditions are those of SQL (page 112), not in `PATTERN`, whose diagram has numbers only. One in `MEASURES` goes to the database, which decides: the list of what a measure can contain has literals, columns and functions, no host variable (page 107; 12.1, 19-45). Oracle Database Free takes one. In Java a pattern with `?` or `{` goes to the driver in its escape `{\ ... \}` (JDBC Developer's Guide 26, A.4.4, which tells of `?` only), so the offset of a parse error is not known there.
- In dynamic SQL a `?` in that `PATTERN` is a quantifier (page 62), not a placeholder. A `?` in a text literal, a quoted name or a comment is not one either.
- A query can begin with `WITH` wherever a query is in parentheses, and after `INSERT INTO` (`with_clause`, page 64); its queries can be `VALUES` (23) and have `SEARCH` and `CYCLE`. In a `WITH` inside another the manual has `VALUES` and recursion as unsupported, and a `WITH` inside a recursive one too (page 64); such a statement goes to the database, which decides. The names of a `WITH` hold in its own query only, also in the lists of tables and columns.
- Not yet, as the grammar does not have them: `GRAPH_TABLE` (a language of patterns of its own), `ANALYTIC VIEW (...)`, external tables in the query (`EXTERNAL`, whose diagrams have no expression) and `FUNCTION` or `PROCEDURE` in `WITH`. With a host variable in such a text the program is refused ("not understood"); without one the text goes to the database.
- Tests: `tables_of_from_with_host_variables`, `tables_of_from_with_host_variables_with_the_database`, `names_of_tables_in_from`, `common_sql_of_oracle_is_understood`, `columns_of_queries_as_sources`, `the_pattern_of_match_recognize_in_java`, `question_marks_of_dynamic_sql_which_are_no_placeholders`.

## Conditions with host variables

The operands of a condition are expressions, and each can have host variables, as `:A || 'X' IS NOT NULL`; `run` and Java send the statement to the database as the program has it. The syntax is that of chapter 6 of the SQL Language Reference 26.

- Tests of one expression: `IS [NOT] NULL` (page 21), `NAN` and `INFINITE` (page 8), `JSON` (page 24), `OF [TYPE] (...)` (page 41), `A SET` and `EMPTY` (pages 12 and 13), `TRUE` and `FALSE`, also of a condition in parentheses (page 43 of chapter 5); in `MODEL`, `IS PRESENT` and `IS ANY` (pages 10 and 11).
- With other expressions: comparisons, also of lists and with `ANY`, `SOME` and `ALL` (pages 5 to 7), `BETWEEN` (page 37), `LIKE`, `LIKEC`, `LIKE2` and `LIKE4` with `ESCAPE` (page 15), `IN` with a list, lists in a list, a query or `VALUES` (page 39; Oracle Database Free 23.26.4 takes `VALUES` only with a list on the left, else ORA-63813), `MEMBER` and `SUBMULTISET` (pages 13 and 15).
- In each expression: `COLLATE` with the name of a collation, as `:A COLLATE BINARY_CI LIKE ENAME` ("COLLATE Operator", pages 4 and 5 of chapter 4), and names with the schema of the table, `SCOTT.EMP.ENAME` (page 3 of chapter 5), with SQL Server also with its database.
- Before `LIKE`, text which the grammar does not have, as `AT TIME ZONE 'UTC'`, is taken if no host variable is in it.
- What the diagrams do not have is refused with a host variable in it ("not understood"); without one the text goes to the database.
- Tests: `conditions_of_expressions_are_understood`, `collations_and_names_with_a_schema_are_understood`, `like_after_text_which_is_not_read`, `conditions_of_expressions_with_host_variables`, `conditions_of_expressions_with_host_variables_with_the_database`.

## Oracle's own SQL in Pro*COBOL

The forms of Oracle's own SQL in the same statements are reported in the same way, before the first
release whose SQL Reference has them, by its "What's New" (to 11.2) or "Changes in This Release" (from
12.1) and the syntax diagram of the statement (test `oracle_sql_of_pro_cobol` and `versions_of_pro_cobol`; the pages are in
`crates/cobaltite-grammars/src/pro_cobol/forms.rs` and `pro_cobol.rs`). The SQL References were compared for each word
(`reference/oracle`, 8.0 to 26):

| Form | First release |
| --- | --- |
| `SAMPLE` | 8.1.5 (`sample_clause`, 7-542; the `SAMPLE` of 8.0 is that of `ANALYZE`) |
| A name for the table of INSERT (`t_alias`) | 8.1.5 (7-512, 7-517; the INSERT of 8.0, 4-452, has none; test `a_name_for_the_table_of_insert_by_version`) |
| `ORDER SIBLINGS BY`; `INSERT ALL` and `INSERT FIRST` | 9.0 (17-10; 16-56) |
| `AS OF SCN`, `AS OF TIMESTAMP` | 9.2 (18-4, 18-6) |
| `VERSIONS BETWEEN`; `MODEL`; `CONNECT BY NOCYCLE`; `CONNECT_BY_ROOT` | 10.1 (19-6; 19-10; 9-3; 4-6) |
| `LOG ERRORS` | 10.2 (17-44) |
| `PIVOT`, `UNPIVOT`; `SKIP LOCKED` | 11.1 (19-7; 19-13) |
| the recursive `WITH`: a list of columns after the name of a query | 11.2 (19-5) |
| `WITH FUNCTION` and `PROCEDURE`; `LATERAL`; `CROSS APPLY`, `OUTER APPLY`; `OFFSET` and `FETCH FIRST` or `NEXT` in a query; `MATCH_RECOGNIZE`; `IS JSON`; `JSON_TABLE` | 12.1 (19-17; 19-22; 19-32; 19-41; 19-44; 6-21; 7-154) |
| `WINDOW` | 20 (p. xxxii) |
| `GRAPH_TABLE`; `SELECT` without `FROM`; `FROM` or `USING` of `UPDATE` and `DELETE`; `OLD` and `NEW` in `RETURNING`; `GROUP BY ALL` | 23 |
| `SET`, `BY NAME`, `BY POSITION` and more than one row in `VALUES` of INSERT | 23 (page 70 of chapter 18; the INSERT of 21, 18-62, has none; test `set_by_name_and_rows_of_insert_by_version`) |
| `PARTITION FOR`, `SUBPARTITION FOR` | 11.1 (17-26) |
| `PERIOD FOR` in `AS OF` and `VERSIONS` | 12.1 (19-7) |
| a table function in `FROM` without `TABLE` | 18 (12-56 of the PL/SQL Language Reference 18) |
| `LIKEC`, `LIKE2`, `LIKE4` | 9.0 (`like_condition::=`, 5-12) |
| `MEMBER OF`, `SUBMULTISET OF`; `IS A SET`, `IS EMPTY`; `IS NAN`, `IS INFINITE` | 10.1 (p. xxxix; 6-26, 6-29; 6-17, 6-19; 6-9) |
| the operator `COLLATE` | 12.2 (4-3) |
| `IN` with `VALUES` | 23 (`in_condition::=`, page 39 of chapter 6) |
| `VALUES` as a table of `FROM` | 23 (page 48 of chapter 19) |
| `QUALIFY` | 26 |
| `JOIN TO ONE` | 26 (page 47 of chapter 19) |
| `NULLS FIRST`, `NULLS LAST` of `ORDER BY` | 8.1.6 (`order_by_clause`, 7-580 of the Oracle8i SQL Reference 8.1.6) |
| `WAIT n` of `FOR UPDATE` | 9.0 (`for_update_clause`, 17-11 of the Oracle9i SQL Reference 9.0.1) |
| `CREATE MATERIALIZED VIEW` | 8.1.5 (`CREATE MATERIALIZED VIEW / SNAPSHOT`, 7-300 of the Oracle8i SQL Reference 8.1.5) |
| `GLOBAL TEMPORARY TABLE`, and `ON COMMIT` of it | 8.1.5 (`CREATE TABLE`, 7-359 of the Oracle8i SQL Reference 8.1.5) |
| a virtual column, `GENERATED ALWAYS AS (...)` | 11.1 (`virtual_column_definition::=`, 12-9 of the SQL Language Reference 11.1) |
| `GENERATED ... AS IDENTITY` | 12.1 (`identity_clause::=`, 12-13 of the SQL Language Reference 12.1) |
| `PARTITION BY HASH`; `PARTITION BY LIST` | 8.1.5 (`hash_partitioning::=`, 7-365 of the Oracle8i SQL Reference 8.1.5); 9.0 (`list_partitioning::=`, 14-15 of the Oracle9i SQL Reference 9.0.1) |
| an index on an expression (a function-based index) | 8.1.5 (`CREATE INDEX`, 7-273 of the Oracle8i SQL Reference 8.1.5) |
| `REGEXP_LIKE` as a condition | 10.1 (p. xxxix, 6-27) |
| `LISTAGG ... WITHIN GROUP` | 11.2 (5-136) |
| `CONTAINERS` in `FROM`; `JSON_EXISTS` and `JSON_TEXTCONTAINS` as conditions; `JSON_VALUE` and `JSON_QUERY` with their clauses | 12.1 (19-6, 19-9; 6-24, 6-27; 7-162, 7-147) |
| `HIERARCHIES` of an analytic view; `ON OVERFLOW` of `LISTAGG`; `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_OBJECT` and `JSON_OBJECTAGG` with their clauses | 12.2 (19-43; 7-191; 7-153 to 7-159) |
| `SHARDS` in `FROM`; `ANALYTIC VIEW` in `FROM`; `OVER (HIERARCHY ...)`; `JSON_EQUAL` as a condition | 18 (p. xxxii, 19-47; 19-41, 19-43; 5-4; 6-26) |
| `JSON_MERGEPATCH`, `JSON_SERIALIZE` and `JSON_TRANSFORM` with their clauses | 19 (pages 151, 165 and 177 of chapter 7, E96310-34) |
| `JSON_SCALAR` with its clauses | 20 (7-176) |
| `TRUE`, `FALSE`, a name or a host variable as a condition (`BOOLEAN`); `VECTOR_EMBEDDING` with `USING`; `<->`, `<=>` and `<#>` | 23 (p. ii, page 34 of chapter 2; page 490 of chapter 7; page 2 of chapter 4) |
| `WITH READ ONLY`, `WITH CHECK OPTION` of a view | 8.0.5 (CREATE VIEW, 4-364 of the Oracle8 SQL Reference 8.0.5) |
| `WITH READ ONLY`, `WITH CHECK OPTION` of the subquery of `DELETE`, `INSERT` and `UPDATE` | 8.1.5 (DELETE, `dml_table_expression_clause::=`, 7-438 of the Oracle8i SQL Reference 8.1.5) |
| `ORGANIZATION HEAP` and `INDEX` of `CREATE TABLE` | 8.0.5 (CREATE TABLE, 4-308 of the Oracle8 SQL Reference 8.0.5) |
| `CREATE SEQUENCE` with `KEEP`, `NOKEEP`, `SESSION` or `GLOBAL`; `SHARING`; `SCALE`, `EXTEND`, `NOEXTEND` or `NOSCALE`; `SHARD`, `NOSHARD` or `IF NOT EXISTS` | 12.1 (`create_sequence::=`, 15-97 of the SQL Language Reference 12.1); 12.2, 18 (15-3); 19 (page 3) |

`ROLLBACK ... FORCE` and `ALTER SESSION SET` are older than 8.0: the Precompilers 1.8 Guide has them
(appendix F, "ROLLBACK (Executable Embedded SQL)"; chapter 3, ALTER SESSION SET), as the Oracle8 SQL
Reference 8.0.5 does, and so does `CREATE SEQUENCE` without the options above (4-281). These and the
rows of `WITH READ ONLY`, `ORGANIZATION` and `CREATE SEQUENCE` above are of the test
`versions_of_pro_cobol`.

The last rows are checked by the test `versions_of_pro_cobol`; the common SQL of the diagram names
of the SQL Language Reference 23ai, which `SELECT`, the DML and the DDL must understand, is tested by
`common_sql_of_oracle_is_understood` (crates/cobaltite-parser/tests/sql_syntax.rs).

The SQL/JSON functions of this table have rules of the grammar; their clauses, each by its own
release, and what PL/SQL forbids in its expressions are in
[compatibility-notes.md](../../dialects/compatibility-notes/procobol.md#the-other-sqljson-functions).

The `FETCH` of the precompiler (`FETCH NEXT C`, `FETCH NEXT ROWSET FROM C FOR n ROWS`) is not the row
limiting clause, nor `QUALIFY(...)` of the analytic views (12.2) the `QUALIFY` of 26. The grammar takes the
flashback clause (`AS OF`, `VERSIONS BETWEEN`) and the partition of a join after a table, so neither is
taken for an alias; `PRIOR` of `CONNECT BY`, `ALL` of `INSERT ALL` and `GROUP BY ALL`, and the `FROM` or
`USING` of a join of `UPDATE` and `DELETE` are not names, so not reported as reserved words of PL/SQL.

The other forms are decided by the SQL Reference of each release (test `oracle_sql_of_pro_cobol`).

Reported, as no name has this syntax:

- A call of a function "with its clauses": a word right after a value, or a word right before a string, in its parentheses, as `JSON_VALUE(D, '$.a' RETURNING NUMBER)`. A function of the user is `name ( [DISTINCT | ALL] expr, ... )` and cannot have that (user_defined_function::=, 6-222 of the SQL Reference 9.2).
- A call of `REGEXP_LIKE`, `JSON_EXISTS`, `JSON_TEXTCONTAINS` or `JSON_EQUAL` as a condition. Before 23 no function of the user can be one: "Oracle SQL does not support calling of functions with boolean parameters or returns" (6-222 of 9.2).
- `TRUE`, `FALSE`, a name or a host variable alone as a condition, as `WHERE TRUE` or `CASE WHEN :X THEN`: before 23 no value is a condition.
- `CONTAINERS(...)` and `SHARDS(...)` as a table of `FROM`, `HIERARCHIES (...)`, `ANALYTIC VIEW (...)` and `OVER (HIERARCHY ...)`: before their releases no table reference or window has that form.

Not reported, as they may be names, which the precompiler takes and the database judges:

- Calls with only expressions in their parentheses, as `REGEXP_SUBSTR(A, 'x')`, `JSON_VALUE(D, '$.a')` or `VECTOR_DISTANCE(A, B, COSINE)`. A function of the user has the same syntax, "anywhere SQL functions can appear" (6-222 of 9.2).
- `CONNECT_BY_ISCYCLE` and `CONNECT_BY_ISLEAF` (10.1), and `TRUE` and `FALSE` as values (23). None is in the reserved words of the releases before (Appendix C, C-1 to C-4 of 9.2), so each can be a column or a function without parameters (Name Precedence, 6-224 of 9.2).
- From 23 on, a call of any function as a condition, as a function can then give a `BOOLEAN`.

The other functions of chapter 7 of the SQL Language Reference 26 with clauses of their own are reported in the same way, by the first release whose SQL Reference has each with its clauses (same test, pages in `forms.rs`). A call with only expressions is not reported, as above.

| Function or clause | First release |
| --- | --- |
| `TRANSLATE ... USING`, `CHR ... USING NCHAR_CS` | 8.0.5 (3-48, 3-25 of the Oracle8 SQL Reference 8.0) |
| `EXTRACT (datetime)`, as `EXTRACT(YEAR FROM D)`; `KEEP (DENSE_RANK FIRST ...)` | 9.0 (6-57; 6-59) |
| `XMLAGG`, `XMLCOLATTVAL`, `XMLELEMENT` and its `XMLATTRIBUTES`, `XMLFOREST` | 9.2 (6-210 to 6-217) |
| `IGNORE NULLS` in the parentheses of `FIRST_VALUE` and `LAST_VALUE` | 10.1 (7-79) |
| `PREDICTION`, `PREDICTION_COST`, `PREDICTION_DETAILS`, `PREDICTION_PROBABILITY`, `PREDICTION_SET`, `CLUSTER_ID`, `CLUSTER_PROBABILITY`, `CLUSTER_SET`, `FEATURE_ID`, `FEATURE_SET`, `FEATURE_VALUE` with `USING`; `XMLPARSE`, `XMLPI`, `XMLQUERY`, `XMLROOT`, `XMLSERIALIZE`, `XMLTABLE` | 10.2 (5-29 to 5-126; 5-227 to 5-232) |
| `COLLECT ... ORDER BY`, `PREDICTION_BOUNDS`, `XMLCAST`; `XMLEXISTS` as a condition | 11.1 (5-49, 5-179, 5-334; 5-344) |
| `RESPECT NULLS`, and `IGNORE NULLS` after the arguments or in `LAG` and `LEAD`; `FROM FIRST` or `LAST` of `NTH_VALUE` | 11.2 (5-103, 5-124, 5-167) |
| `CLUSTER_DETAILS`, `CLUSTER_DISTANCE`, `FEATURE_DETAILS`; the data mining functions with `OVER` | 12.1 (7-44, 7-48, 7-111; p. xxxiii) |
| `DEFAULT ... ON CONVERSION ERROR` and a format in `CAST`; `VALIDATE_CONVERSION`, `APPROX_MEDIAN`, `APPROX_PERCENTILE` (`DETERMINISTIC`), `FEATURE_COMPARE` | 12.2 (p. xxxvi, 7-51; 7-395, 7-30, 7-33, 7-119) |
| `APPROX_RANK` with `PARTITION BY` and `ORDER BY` | 18 (7-40) |
| `FROM_VECTOR`, `VECTOR_SERIALIZE` (`RETURNING`), `VECTOR_CHUNKS`, `TIME_BUCKET` (`ON OVERFLOW`) | 23 (pages 168, 493, 477 and 412 of chapter 7) |
| `GRAPHQL` with `PASSING` | 26 (page 194 of chapter 7) |

The other functions of that chapter have only expressions, or strings, in their parentheses, as `DATEADD (DAY, 1, D)` and `CALENDAR_YEAR (D)` (26). The words of these clauses which the grammar takes as names, the field of `EXTRACT`, `ASC` and `DESC` after `ORDER BY` in a call, and `INTO` of a data mining function, are not reported as reserved words of PL/SQL.

The SQL macros (19) are declared by `SQL_MACRO`, which "can appear in the following SQL statement: CREATE FUNCTION Statement" ("SQL_MACRO Clause", page 154 of chapter 13 of the PL/SQL Language Reference 19, E96448-09). A program can embed `CREATE FUNCTION` ("Creating Stored Subprograms", 6-16 of the Programmer's Guide 19, the same in 8.0.5 to 26), so there:

- `SQL_MACRO` is reported before 19;
- `SQL_MACRO (SCALAR)` and `SQL_MACRO (TABLE)`, with or without `TYPE =>`, before 21 (14-166 of the PL/SQL Language Reference 21c);
- the call of a macro is not reported, as it is that of any function, in `FROM` (a table macro) or, from 21, where other functions can be (a scalar macro).

Pro*COBOL embeds the statements which create a unit of PL/SQL, with or without `OR REPLACE` and `EDITIONABLE` or `NONEDITIONABLE` (Pro\*COBOL Programmer's Guide 10.2, "Creating Stored Subprograms", 6-15, 6-16; PL/SQL Language Reference 23, chapter 15):

| Unit | In the program | The text which the database gets |
| --- | --- | --- |
| `PROCEDURE`, `FUNCTION`, `PACKAGE`, `PACKAGE BODY`, `TYPE BODY`, a `TRIGGER` with a block | Static | With the semicolon after its last `END` |
| `TYPE`, a `TRIGGER` with `CALL` | Static | Without a semicolon at the end |
| Any | The text of `EXECUTE IMMEDIATE` or `PREPARE` | As the program has it: a unit which ends with `END` needs its semicolon there, or the database makes it invalid; a trigger with `CALL` must have none |

- The grammar takes a package with the rules of PL/SQL, so `:=` is an assignment and not a host variable.
- `:NEW` and `:OLD` of a trigger are possible by `EXECUTE IMMEDIATE`, or `PREPARE` and `EXECUTE`, only. In a static statement a name after a colon is a host variable, and `:NEW.A` is refused as not defined.
- A unit which does not compile is no error: "The failure generates a warning, not an error" (6-16). The database keeps it as invalid. After a static `CREATE` of a procedure, function, package or package body SQLCODE is 0, SQLSTATE 01000, and SQLWARN0 and SQLWARN5 are "W" (8-9), which `WHENEVER SQLWARNING` and an ORACA with ORASTXTF 2 see.
- The guide does not tell what these have after any other statement which the database ends with the same warning, ORA-24344: `CREATE` of a type, type body or trigger, `CREATE FORCE VIEW`, `ALTER ... COMPILE`, and every text of `EXECUTE IMMEDIATE` or `PREPARE`. It is the point `USQ120`: the program stops there by default, after the database has executed the statement. `--unspecified USQ120=measured` sets the same flags, with a warning ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- With the answers of a description, `sqlwarn = [5]` sets the two flags. SQLSTATE stays 00000 without `sqlstate = "01000"`:

  ```toml
  [[sql]]
  statement = "CREATE PROCEDURE P1 ..."
  sqlcode = 0
  sqlstate = "01000"
  sqlwarn = [5]
  ```

Tests: `the_units_of_plsql_which_a_program_makes_6_15_8_9` and tests/oracle/packagebody (the database; run, compiled and Java), `create_package_body_of_pro_cobol`, `sqlwarn5_by_an_answer_8_9`, `replace_in_exec_sql_is_no_replace_statement`.

Not reported either, by decision:

- `GROUP BY` by an alias or a position (23). Its syntax, a name or a constant, is that of the older releases; before 23 the database judges the name and takes the constant as a value, and from 23 a position counts only with the parameter `group_by_position_enabled`, which is false by default ("Changes in This Release", p. ii, and "Restrictions on the GROUP BY Clause" of SELECT, chapter 19 of the SQL Language Reference 23ai).

## What has to be declared first in Pro*COBOL

These are refused before the run, as the precompiler gives no program for them. "Before" is the place in the source, not the way of control.

- `OPEN`, `FETCH`, `CLOSE` or `CURRENT OF` of a cursor before its `DECLARE CURSOR` (Pro\*COBOL Programmer's Guide 10.2, 5-10, E-18).
- Two cursors whose names have the same first 31 characters: no more are significant (5-9), so they are one cursor declared twice.
- `WITH HOLD` of a cursor `FOR UPDATE` (3-11, E-18), or of one which `CURRENT OF` names anywhere in the source, as the precompiler adds `FOR UPDATE` to it (3-16).
- `AT` or `CONNECT ... AT` with a name before its `DECLARE ... DATABASE` (3-5, E-19). A host variable after `AT` needs none.
- `ROLLBACK TO` a savepoint, and `ROLLBACK FORCE`, with `RELEASE` (3-14, E-56, E-57).

**Programs this changes.** The examples are programs of `apps/cobaltite-cli/tests/oracle-statements/`, which show the new result. `PST-380` to `PST-389` are in `crates/cobaltite-interp/tests/sql/ref_data.rs`, those from `PST-390` in `sql_insert.rs` and `sql_syntax.rs` of the parser and in `cases.rs` beside it.

| A program which | Old result | New result | What to do | Example |
| --- | --- | --- | --- | --- |
| uses a cursor above its `DECLARE` in the source | it ran | refused before the run | Move the `DECLARE` up; control does not have to pass it | `PST063`, `PST224` |
| has two cursors whose names differ after character 31 only | two cursors | refused before the run | Give one a name which differs earlier | `PST064`, `PST226` |
| declares a cursor `WITH HOLD ... FOR UPDATE` | it ran | refused before the run | Drop `WITH HOLD`, or use ROWID instead of `CURRENT OF` (7-14) | `PST067` |
| declares a cursor `WITH HOLD` and names it in `CURRENT OF` | it ran | refused before the run | Drop `WITH HOLD`, or use ROWID instead of `CURRENT OF` (7-14) | `PST268` |
| uses `AT` with a name without `DECLARE DATABASE` | it ran | refused before the run | Add `EXEC SQL DECLARE <name> DATABASE END-EXEC` above it | `PST123`, `PST233` |
| ends the transaction by `ROLLBACK TO ... RELEASE` | it ran | refused before the run | `ROLLBACK WORK RELEASE`, or `ROLLBACK TO` without `RELEASE` | `PST142`, `PST147` |
| executes a dynamic block with a place-holder which occurs twice, and gives it one host variable | the value for both | the program stops at the `EXECUTE` (`USQ123`), and the message says what to write | Give a host variable for each appearance (9-22): the same one again where the block gives a value to one appearance at most (`USING :X, :X` for `:A := :A + 1`), different ones where it gives a value to two | `PST240`, `PST239`, `PST238` |
| executes a dynamic block which gives a value to two place-holders, and gives both the same host variable | the value of the last one; with one name for both the program stopped | the program stops at the `EXECUTE` (`USQ125`) | Give each of them its own host variable | `PST262`, `PST275`, `PST272` |
| gives one host variable for a place-holder which a dynamic block writes and for a later one of another name which it only reads | the host variable kept the value which it had | the value which the block writes | Nothing; use a second host variable to keep the old value | `PST276` |
| runs with answers (`--input`) and gives a dynamic statement more or fewer host variables than it has place-holders | the answer | the program stops at the `EXECUTE` or `OPEN` (`USQ123`), as with the database | Give one host variable for each place-holder (9-11) | `PST084`, `PST096` |
| sets an item with `VALUE` above WITH MAX in a descriptor, or gets one with `VALUE` 0 | the program stopped | -2147, and the program goes on | Give a number from 1 to WITH MAX; test SQLCODE | `PST110`, `PST111` |
| gets an item with `VALUE` above WITH MAX from a descriptor | 1403 | the program stops at the `GET` (`USQ124`) | Get the items up to COUNT only, or accept 1403 with `--unspecified USQ124=unguaranteed` | `PST254`, `PST263` |
| sets `COUNT` above WITH MAX in a descriptor | the program stopped | -2148, and the program goes on; COUNT stays | Allocate the descriptor with a larger WITH MAX; test SQLCODE | `PST112` |
| describes a statement with more columns than WITH MAX | the program stopped | the program stops at the DESCRIBE (`USQ161`) | Allocate the descriptor with a larger WITH MAX, or give `--unspecified USQ161=unguaranteed`, with which COUNT is -n and SQLCODE 0, with a warning | `PST114`, `PST256`, `PST257` |
| has a name of Method 4 longer than MAX-VNAMEL | the program stopped at the DESCRIBE (`USQ030`) | the name is cut to MAX-VNAMEL; when the program reads that CUR-VNAMEL after the DESCRIBE, it stops there (`USQ160`) | Nothing where CUR-VNAMEL is not read; otherwise read no CUR-VNAMEL, or give `--unspecified USQ160=unguaranteed`, with which CUR-VNAMEL is the complete characters of the stored cut name, with a warning | `PST-401` to `PST-416` |
| a project file or the command line sets `USQ030` or its old name `unspecified.sql.describe-name-too-long` | the setting was accepted | refused before the run: `USQ030 is no longer a point, so remove this setting: ...` | Remove the setting | `retired_usq030_setting_is_refused` |
| sets `COUNT = 0` in a descriptor | 0 | -2148; COUNT stays | Give the number of items; leave out `USING` where there is none | `PST113`, `PST255` |
| sets `LENGTH = 0` in a descriptor | 0 | -2150; the statement sets nothing | Give the length of the host variable | `PST258` |
| uses a descriptor which is not allocated, or allocates one twice | the program stopped | -2145 or -2146, and the program goes on | Test SQLCODE, or have WHENEVER SQLERROR in force | `PST108`, `PST259` |
| gives `REF` of a parameter in one `CALL`, and uses the descriptor in a later `CALL` with other arguments | the arguments of the later `CALL` were used | those of the `CALL` with the `SET` | Repeat the `SET` in each `CALL` to use its arguments | `PST-380`, `PST-389` |
| gives `REF`, or `DATA`, of a parameter in a called program, and uses the descriptor in the caller | the program stopped; in Java the value was lost | the argument is used | Nothing | `PST-381`, `PST-383`, `PST-385` |
| moves a record by `SET ADDRESS OF` after `REF` of an item in it | the new place was used | the place at the `SET` | Repeat the `SET` after `SET ADDRESS OF` | `PST-384` |
| gives `REF` of a parameter of a parameterized section, and uses the descriptor after the `PERFORM` | the program stopped; in Java the value was lost | the argument is used; the translation to Java refuses it | For Java, give `REF` of the item itself | `PST-400` |
| uses a descriptor with `REF` of an item whose program was cancelled, or of LOCAL-STORAGE after the call | it went on, and the value was lost | the program stops at the `FETCH`, `EXECUTE` or `OPEN` | Keep the item in WORKING-STORAGE, without `CANCEL` | `PST-386` |
| has `INSERT ... SET`, `BY NAME` or `BY POSITION`, or a host variable after the first row of `VALUES` | refused before the run (for the first three, where a host variable is in it) | the database executes it; before 23ai it gives its error | Nothing | `PST-390` to `PST-393` |
| the same, checked in strict mode with a version before 23 | "not understood", or no report | reported as not of that version | Set the version of your release, or use `VALUES` with one row, or a query | `PST-395` |
| has `GRANT` or `REVOKE` of system privileges, `GRANT` with `IDENTIFIED BY`, or another form of `GRANT` which was not known | refused before the run, as not understood | the database executes it | Nothing | `PST-399` |
| executes a dynamic INSERT, UPDATE or DELETE with RETURNING, its host variables in `USING` | -925 | the program stops at the `EXECUTE` | Use `INTO DESCRIPTOR` | `PST249`, `PST105` |

One host variable can stand for several place-holders of a block (6-14). It takes the value of the one which the block writes; the others, which the block only reads, give none (9-22, `PST239`, `PST271`). Where the block gives two of them different values, no page says which one it keeps (`USQ125`):

- Where the text of the block gives both a value, the program stops before the block runs, and the database does nothing (`PST262`, `PST275`).
- Where both are arguments of a call, the program stops after the block, and the message says that it was executed. What the block committed stays in the database (`PST273`); its other changes are rolled back, as the program ends without COMMIT (3-14, `PST272`). So it is too with one host table for two parameters OUT (`PST278`), or for one IN OUT and one OUT (`PST277`); for one IN and one OUT it takes the values of the one OUT (`PST274`), also in an autonomous block (`PST279`). The database is asked for this before the block runs; an error which it gives then, such as a lost connection, is that of the `EXECUTE`.
- With `--unspecified USQ125=unguaranteed` the host variable takes the value of the last place-holder which the block gives a value, with a warning (`PST264`, `PST266`).

Tests: `what_pro_cobol_refuses_by_the_source_5_9_5_10_3_5_3_11_3_14`, `declared_in_another_program_of_the_source_5_10_3_5_e_18`, `declarations_of_pro_cobol_in_a_copybook`, `another_number_of_host_variables_9_11_9_22_usq123`, `programs_which_are_refused`.

## Programs of one source

Cursors and prepared statements can be used by all programs in the same source file, and a
cursor can only be declared once in it. The documents of all three precompilers tell that.
`OPEN` in another program than the one with the `DECLARE` is refused if the query has
host variables, as it is not told which ones are meant there, unless `OPEN` has `USING`. Its host
variables give the values of those of the query, one for one, as in `DECLARE CURSOR` of the SQL
Reference of Db2; in an entry they still have the names of the query.

## After COMMIT, and the SQLCA

After `COMMIT` a cursor without `WITH HOLD`, and after `ROLLBACK` any, can be closed or not,
depending on the database. So a `FETCH` needs its own entry then. Opening a cursor which
is open is an error for the same reason.

The copybook of the `SQLCA` has to be found, with `--preprocess`, and `--sql` for the built-in one.
With `--sql hirdb` it is there without a copybook, as the preprocessor of HiRDB adds it; it is the
same one in all programs. It is refused for dialects with addresses of 64 bits, where its numbers
depend on the operating system.

- [The SQLCA and the answers of Pro*COBOL](sqlca.md)
- [Options of Pro*COBOL](procobol-options.md)
- [A database for Pro\*COBOL](databases.md#a-database-for-procobol)
- [Databases of COBOL](databases.md#databases-of-cobol)
- [The interpreter of PL/SQL](interpreters.md#the-interpreter-of-plsql)
- [The interpreter of T-SQL](interpreters.md#the-interpreter-of-t-sql)
- [OpenESQL](openesql.md)
