# Databases

English · [简体中文](../../zh/using/input/databases.md) · [日本語](../../ja/using/input/databases.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

## A database for Pro\*COBOL

`[database]` says which Oracle Database the statements of Pro\*COBOL (`--sql oracle`) are for, and what
executes the blocks of PL/SQL:

```toml
[database]
kind = "oracle:23"                    # "oracle", or with the major version of the server
connect = "//localhost:1521/FREEPDB1" # where CONNECT connects without USING
plsql = "database"                    # "database", "interpreter" or "mock"
```

- `kind` is `"oracle"`, or `"oracle:"` with the major version, such as `"oracle:23"`. Oracle AI Database 26ai
  is release 23.26, of major version 23.
  - With the version, `CONNECT` checks that the server has it, and refuses another one with both versions in
    the message.
- With `connect` the database executes the statements.
  - `CONNECT ... USING` of the program comes before `connect`.
  - The old name `default` is refused, with a message which says `connect`.
- Without `connect` the answers of the file (`[[sql]]`, `other-sql`) stand for the database, and a statement
  without an answer is refused.
- `plsql` says what executes the blocks of PL/SQL:
  - `"database"`, the default with `connect`: the database. Refused without `connect`.
  - `"interpreter"`: Cobaltite's own interpreter, see [The interpreter of PL/SQL](interpreters.md#the-interpreter-of-plsql).
  - `"mock"`, the default without `connect`: the answers of the file.
- With `connect` the file has no `[[sql]]` and no `other-sql`, except with `plsql = "mock"`, where they answer
  the blocks.
- `[database.session]` gives USER, UID and SYS_CONTEXT('USERENV', ...) to the interpreter without a database;
  it needs `plsql = "interpreter"` and is an error with `connect`, see
  [The interpreter of PL/SQL](interpreters.md#the-interpreter-of-plsql).
- Tests: `a_description_with_a_database` (crates/cobaltite-description), `a_database_for_pro_cobol`
  (crates/cobaltite-interp/tests/sql), and with Oracle Database Free `the_version_of_kind_is_that_of_the_server`.

ORACLE_HOME, which a client of Oracle may need, also makes the options in the `pcbcfg.cfg` there count for the program. If results differ from those on a machine without it, or `COMP-5= no` is refused, see [With ORACLE_HOME set](procobol-options.md#procobol-oracle-home).

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`, or `CONNECT :USR-PWD` with `user/password`, connects as the
program says. The database gets the text of each statement with its host variables as bind variables:
those of numeric items as `NUMBER`, the others as texts, and NULL where the indicator is negative. What it
gives is put into the host variables, the SQLCA and `SQLSTATE` as with an answer; an error `ORA-n` is the
`SQLCODE` `-n`, with its message, and the `SQLSTATE` of Table 8-4 of the Programmer's Guide.

What is sent to the database can be logged: with the environment variable `COBALTITE_DATABASE_LOG` naming
a file, `run` and compiled programs write into it a line of JSON for each call, as
`["execute","UPDATE T SET N = :1",[["5","Number"]]]`: the text, each bind variable's value (null for NULL)
and the type it is sent as: `Text` (a VARCHAR2), `Number`, `Date`, `Boolean` or `Raw` (a RAW, as the hexadecimal characters of its bytes), and `Blob`, `Clob`, `Nclob` or `Bfile` for a locator of a LOB. The Java translation, through JDBC, writes the same lines with the
system property `cobaltite.database.log` ([java.md](../../translation/java.md#a-database-through-jdbc)).

The log has the bytes which the database gets. A text which is ASCII is a JSON string; any other text (of the statement, a value,
an element of a host table, a piece of a CLOB) is `["bytes","<hex>"]`, its bytes in the character set of NLS_LANG, in which the
connection is made (UTF-8 without one), as X'8790' of JA16SJIS is `["bytes","8790"]` (Pro*COBOL Programmer's Guide 12.2, 4-33;
Globalization Support Guide 19, GUID-372A5104). The text of an NCLOB, which goes in UTF-8, is a JSON string. With
`plsql = "interpreter"` the log is that of the inner connection of the interpreter, which is made in UTF-8: its texts are the
bytes of UTF-8.

- `OPEN` executes the query and fetches rows ahead: see [rows fetched ahead](#rows-fetched-ahead). `SQLERRD(3)` counts the rows
  which the `FETCH` statements got so far.
- A cursor declared `SCROLL` is a scrollable cursor of OCI (Pro\*COBOL Programmer's Guide 23, 5.6.1.3).
  - `FETCH` `FIRST`, `PRIOR`, `NEXT`, `LAST`, `CURRENT`, `ABSOLUTE n` and `RELATIVE n` move it to a row and
    fetch that row. Rows are numbered from 1 and `CURRENT` is `RELATIVE 0` (OCI Programmer's Guide 19c,
    "About Using Scrollable Cursors in OCI", OCIStmtFetch2). `BEFORE` and `AFTER` are of Db2 and refused.
  - A `FETCH` which gets no row is NOT FOUND: +1403, or +100 with MODE=ANSI, ANSI14 or ANSI13. Oracle
    Database Free gives that for `ABSOLUTE 0` and `ABSOLUTE -1` too.
  - `SQLERRD(3)` is the largest number of a row which the cursor fetched since `OPEN` (Pro\*C/C++ Programmer's
    Guide 19c, 8.4.4, of the same runtime).
  - After a `FETCH` beyond the rows, where the cursor is is refused, with answers as with a database: no
    guide tells. Through ODPI-C Oracle Free gave NOT FOUND to `CURRENT` and then row 4 to `PRIOR` after a
    `NEXT` beyond 5 rows, which is ODPI-C's own count (`dpiStmt_scroll`), not Oracle's. Checked and silent:
    OCI Programmer's Guide 19c, `OCIStmtFetch2`; Pro\*C/C++ Programmer's Guide 19c, 6.6.1.3, 8.4.4;
    Pro\*COBOL Programmer's Guide 8.1.5 to 26, 23, 5.6.1.3. A `FETCH` which does not depend on the position
    (`FIRST`, `LAST`, `ABSOLUTE`) goes on.
  - Tests: apps/cobaltite-cli/tests/oracle/scroll.cbl and oracle-refused/scroll-beyond.cbl.
- A column of a date, a time, an interval, a LOB, RAW or BOOLEAN goes into a character host variable as the
  database converts it, as Pro\*COBOL makes it convert for a character host variable:
  - `DATE`, `TIMESTAMP`, `TIMESTAMP WITH TIME ZONE` and the intervals are texts in the formats of the
    session: `NLS_DATE_FORMAT`, `NLS_TIMESTAMP_FORMAT` and `NLS_TIMESTAMP_TZ_FORMAT` (Pro\*COBOL
    Programmer's Guide 10.2, 4-36, "Explicit Control Over DATE String Format"; 23, 4.12). A character host
    variable in a `DATE` column is converted by the database too, with the same format (10.2, 4-36).
  - A `CLOB` or `NCLOB` is its whole text (SQL Language Reference 23, Table 2-9), cut to its host variable as
    any text is, with its length in the indicator (G 4-19); Oracle Free gave 5000 for one of 5000 characters.
  - `RAW` and `LONG RAW` become hexadecimal characters, as `RAWTOHEX` gives them (Pro\*COBOL Programmer's
    Guide 23, 4.13.5).
  - A `BLOB` has no conversion to characters (Table 2-9): the database gives ORA-00932.
  - A `BOOLEAN` of Oracle 23 goes into a `PIC 9` as 1 or 0, and into a `PIC X` as `TRUE` or `FALSE` (23, 5.4).
  - Tests: apps/cobaltite-cli/tests/oracle/datetime.cbl.
- Each connection is a session of its own, with its own transaction and NLS settings: the default one, and
  one for each name of `AT`, in each runtime context (G 3-3 to 3-6, 12-7).
  - `AT name CONNECT ...`, `CONNECT ... AT name USING ...` and `AT :host` connect and use the connection of
    that name (3-3 to 3-5, E-12; 19c, E.9 CONNECT, GUID-8E024106); the host variable of `AT` names it and is no
    bind variable. `CONNECT ... AT` alone does not make the default connection.
  - `AT a CONNECT ... AT b ...`, with AT both before and within CONNECT, is refused before the program runs: AT is
    one or the other (19c, E.9 CONNECT, GUID-8E024106; 3-4).
  - `OPEN`, `FETCH` and `CLOSE` are at the connection of the `DECLARE` of their cursor (3-5).
  - `COMMIT`, `ROLLBACK` and `RELEASE` end the transaction of their own connection; `RELEASE` ends that
    connection only.
  - A statement at a connection which is not there, or no more, gets ORA-01012 "not logged on", as one
    before the first `CONNECT` does.
  - After `CONTEXT USE :c` the statements are at the connections of that runtime context, and a cursor of
    one context is not one of another (12-7).
  - Tests: apps/cobaltite-cli/tests/oracle/at.cbl; `connect_at_a_database_using_guid_8e024106` in
    apps/cobaltite-cli/tests/oracle.rs and in crates/cobaltite-interp/tests/sql/cases.rs.
- Statements which change no rows:
  - `UPDATE` and `DELETE` of no rows are NOT FOUND: +1403, or +100 with MODE=ANSI, ANSI14 or ANSI13
    (G 8-7, 8-15). This holds for static and dynamic SQL.
  - `INSERT` of no rows is +100 with MODE=ANSI, ANSI14 or ANSI13 (8-7). With MODE=ORACLE it ends well.
  - `MERGE` of no rows ends well. The manual has no `MERGE`.
- `INSERT`, `UPDATE` and `DELETE` with `RETURNING` or `RETURN ... INTO` put what the database returns
  into the host variables of `INTO`, as `SELECT ... INTO` gets its row (G 5-7, E-24, E-42, E-65).
  - A NULL sets the indicator to -1.
  - With no rows, the host variables keep their values, and `UPDATE` and `DELETE` are NOT FOUND.
  - More than one row is refused, with the answers as with a database. What host variables which
    are not tables get then is decided by SQLLIB, Pro*COBOL's runtime, not by the server: the server
    returns every row, and ODPI-C gets them all without an error. Checked and silent:
    - "DML Returning Clause" of the Programmer's Guides 8.1.5 to 26 (10.2, 5-7; 23, 5.3.3); 8.0.5 has
      no RETURNING.
    - DELETE, INSERT and UPDATE of Appendix E (10.2, E-24, E-42, E-65).
    - SQL Language Reference 23, returning_clause, which has bind arrays for several rows.
    - Pro*C/C++ Programmer's Guide, of the same runtime: "The DML Returning Clause" of 19c (6.4) and 23ai,
      whose only word on several rows is for ANSI dynamic SQL, and "Host Arrays" of 8.0, 8.1.5, 9.2 and 19c.
    - SELECT_ERROR, SQL-02112 and ORA-01422 (Pro*COBOL and Pro*C guides, Error Messages 8.0.5 to 21):
      each is for `SELECT ... INTO` only.
    - The Programmer's Guide to the Oracle Precompilers 1.8 and the Pro*COBOL Supplement 1.8: no RETURNING.
    - OCI Programmer's Guide 9.2 and 19c, "Array Interface for DML RETURNING Statements": a buffer of one
      row which gets more gives OCI_SUCCESS_WITH_INFO, with the DML done. Whether SQLLIB passes that on,
      and which row the host variable keeps, no page tells.
- `CURRENT OF` is the row which the cursor fetched last (G 4-6, 5-12).
  - A cursor which `CURRENT OF` names gets `FOR UPDATE` if it has none, as Pro*COBOL adds it (3-16).
    Its query brings the ROWID of each row with it.
  - After a `FETCH` into host tables it is the last row which that `FETCH` returned, also with `FOR n`
    and in a last batch with fewer rows, which is NOT FOUND: CURRENT OF refers "to the latest row
    returned by a FETCH statement" (7-13). It is one row, never the whole batch: host tables in the
    `UPDATE` or `DELETE` itself are refused (7-5). For each row of a batch the guide selects the ROWID
    into a host table (7-14). Test: `current_of_after_a_fetch_of_host_tables_7_13`.
  - A `FETCH` from a cursor `FOR UPDATE` after the end of its transaction is ORA-01002 "fetch out of sequence"
    (3-16), whatever ended it: `COMMIT`, `ROLLBACK`, a data definition statement, or a `COMMIT` in a block of PL/SQL,
    in a procedure or in another program. No row of such a cursor is [fetched ahead](#rows-fetched-ahead).
    Tests: `no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`, `a_cursor_for_update_is_answered_by_the_database_3_16`.
  - In Java, a cursor `FOR UPDATE` declared `SCROLL` has its rows in the JDBC driver. A `FETCH` after `COMMIT`, `ROLLBACK`, a
    data definition statement or a block with one of them in its text is ORA-01002 too. After another block of PL/SQL, `CALL` or
    `ROLLBACK TO`, only the database knows whether the transaction ended: the `FETCH` of a row which the driver has not yet got
    is ORA-01002, and that of a row which it has stops with "not supported in Java".
    Open the cursor again after such a statement, or declare it without `SCROLL`.
    Test: `a_scrollable_cursor_for_update_after_a_procedure_in_java_3_16`.
  - `CURRENT OF` is not allowed in dynamic SQL (5-13): the database refuses the statement with ORA-03001.
  - `CURRENT OF` a cursor which is not open, or which has no current row, is SQL-02118 "Invalid row for
    a WHERE CURRENT OF operation", SQLSTATE 24000, and changes no rows. The cursor has no current row
    when no `FETCH` has been done or the last one found nothing. The manual says only that this
    "results in an error and processes no rows" (5-12); the code is from Database Error Messages, the
    SQLSTATE from Table 8-4.
  - Each runtime context of `CONTEXT USE` has its own cursors (12-6, 12-7), and so its own current row, also of a cursor of the
    same name (`PST327` to `PST329`). **Programs this changes:** in earlier versions `CURRENT OF` took the row which the last
    `FETCH` of any context got, and could change that one. Nothing is to be done in the program; look at the data which such
    a program changed.
  - `CURRENT OF` a cursor of more than one table (a join, a list of tables, `UNION`) is not allowed,
    with the answers as with a database: "You cannot use the CURRENT OF clause with a cursor declared
    with a join" (5-12). Tests: apps/cobaltite-cli/tests/oracle-refused.
- `SELECT ... INTO` fetches one row more than it takes: none is "not found", two are `-2112` with `21000`
  (SQL-02112 of Table 8-4), or with `SELECT_ERROR=NO` the first.
- A block of PL/SQL (`EXECUTE BEGIN ... END; END-EXEC`) and `CALL` give back what they assign to their host
  variables; in the block a host variable is one bind variable wherever it is. `CALL` is the CALL of SQL,
  as it is (G E-9), so that a name which is not there is ORA-06576; with `INTO` the value which the
  function returns goes into its host variable as a row of a query does, NULL as well (6-16).
  A `CALL` in dynamic SQL does the same: [a prepared CALL](#procobol-prepared-call).
- `COMMIT`, `ROLLBACK` and `RELEASE` end the transaction and the connection. `COMMIT COMMENT 'text'`, also
  with `RELEASE`, `ROLLBACK TO SAVEPOINT`, and `COMMIT` and `ROLLBACK FORCE`, which end an in-doubt
  distributed transaction and leave the current one (G E-11, E-56), are given to the database as they are. Oracle
  Database Free 23 gives ORA-00922 to `FORCE 'text', integer`, which its SQL Language Reference 23 has
  (COMMIT, FORCE Clause). Dynamic SQL of methods 1 to 3 is executed as well; the
  database parses the text at [`PREPARE`](#prepare).

- `FETCH` into host variables of `EXEC SQL VAR`: what it gets goes through the external datatype, as with an
  answer (G 4-34 to 4-38). This also holds for the host variables of the query of a cursor.
- What a statement sends of `VAR` is its text or number.
  - `NUMBER` and `VARNUM` send the number which their bytes are (4-7, 4-8, Table 4-13 on 4-38).
  - `RAW`, `LONG RAW`, `VARRAW` and `LONG VARRAW` send their bytes as a RAW, which Oracle takes with no
    conversion (Pro\*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22): `DUMP` of one
    gives type 23 (varmf.cbl). A RAW or LONG RAW column which
    SELECT INTO or FETCH puts into one of them comes as its bytes ([sql.md](sql.md#exec-sql-var-and-arraylen-of-procobol)).
  - `ROWID` sends the text of the ROWID which a statement put into it, without the spaces which fill it. The
    manuals tell nothing of its bytes ("you can assume nothing about its contents", 4-7), and the database
    gives a ROWID as a text (Table 4-7 on 4-14, note 6). Oracle Free took it in `WHERE ROWID =`.
  - The answers of a description compare a `RAW`, `LONG RAW`, `VARRAW` or `LONG VARRAW` as bytes. Bytes which are a
    text in UTF-8 match that text in `with`; any bytes match `{ hex = "..." }`, such as X'0102ABFF', or the bytes of
    日 in a source in Shift_JIS (`{ hex = "93FA" }`). They are not read as U+FFFD, which other bytes would be too, and
    a statement which does not compare them goes on (varsend.cbl).
  - A `ROWID` is its text in ASCII; other bytes are refused, naming them.
  - Test `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`, which the Java translation runs too.
  - `DATE` sends a DATE of the database, from its 7 bytes (4-4); `BOOLEAN` a BOOLEAN, TRUE for "TRUE", "true"
    and integers other than 0, FALSE for "FALSE", "false" and 0 (Programmer's Guide 23, 4.1.2.24). A block of
    PL/SQL gives them back as such. Oracle Free took them in `INSERT` and `WHERE`, and gave back a DATE plus 1 and
    `NOT` of a BOOLEAN; a `PIC X(5)` of BOOLEAN then has `FALSE`.
  - Refused: the raws in a block of PL/SQL, which would give back characters, and a host table of `DATE` or
    `BOOLEAN` in a block, which would be bound to a PL/SQL table of characters.
  - Tests: tests/oracle/varsend, varrowid and vardate (also with the interpreter of PL/SQL); `var_rowid_of_pro_cobol` in
    crates/cobaltite-interp/tests/sql/cases.rs.
- `FETCH` into host tables gets as many rows as they have, or `ARRAYLEN` says; the last batch, with fewer rows,
  ends with NOT FOUND, and `SQLERRD(3)` counts all rows so far (G 7-4 to 7-7). Test: tests/oracle/fetchvar.
  - An error at a row, also of `SELECT INTO` and of a cursor variable, leaves the rows before it in the tables, and `SQLERRD(3)`
    counts them (7-6, 8-6). Test: tests/oracle/sqlrows.
- An error of a row comes with the statement which fetches it: [rows fetched ahead](#rows-fetched-ahead).
- `INSERT`, `UPDATE`, `DELETE` and `MERGE` with host tables, also of `USING` in dynamic SQL, are one execution
  for all elements, or for those of `FOR :n` (G 7-9 to 7-12). A group in `VALUES` goes as its items ([groups and FOR](sql.md#procobol-groups-and-for)).
  - `SQLERRD(3)` has the rows processed, of all elements together. An error stops at its row, and
    `SQLERRD(3)` then has the rows before it (7-6): Oracle Free gave 1 for a duplicate key in the second row.
  - `UPDATE` and `DELETE` which find no row for any element are NOT FOUND, as without tables (8-7, 8-15).
  - Host tables with `CURRENT OF` are not allowed (7-5, 7-11), and neither is `FOR`, also with host variables which are no
    tables: only one row is the current one (7-13). The program is refused before it runs (`PST321` to `PST324`); leave `FOR`
    out. The words `WHERE CURRENT OF` in a literal are no `CURRENT OF` (`PST325`): such a statement with host tables was
    refused in earlier versions.
- `SELECT INTO` host tables gets as many rows as the smallest table has (7-5, 7-7).
  - No row is NOT FOUND, as without tables. More rows than that are SQL-02112, or with `SELECT_ERROR=NO` the
    first ones (7-5, 14-40).
  - Fewer rows than the tables have, but some, are refused with a database, as what Pro\*COBOL gives then no
    guide tells; an answer has to give its `sqlcode`. `FETCH` is NOT FOUND then (7-6).
    Checked and silent: Pro\*COBOL Programmer's Guide 8.1.5 to 26, "Selecting into Tables" (10.2, 7-5);
    Pro\*C/C++ Programmer's Guide 19c, 8.4; OCI Programmer's Guide 19c, `OCIStmtExecute`.
  - What `SQLERRD(3)` has after SQL-02112 is not known: a program which reads it ends there, with why,
    with answers as with a database. The manuals call it "undefined" after an error, except for an error
    "during a table operation", where it has the rows processed before the row of the error; they do not
    tell whether SQL-02112 is such an error, nor at which row. Checked: Pro\*COBOL Programmer's Guide
    8.0.5, 10.2 and 23 (7-5 to 7-7, 8-9, SELECT_ERROR 14-27); Programmer's Guide to the Oracle Precompilers
    1.8 (chapters 8 and 9); SQL-02112 (ORA-02112) of Error Messages 8.0.5 and 19. Test:
    `more_precompiler_options`. Without tables it keeps the value of the statement before, as after
    other errors.
- Tests: tests/oracle/tables and oracle-refused/select-fewer.
- A host table in a block of PL/SQL is bound to a PL/SQL table (`INDEX BY BINARY_INTEGER`) of the procedure
  which the block calls, IN, IN OUT or OUT, and the block is executed once (6-10 to 6-12).
  - All its elements are passed, or as many as `ARRAYLEN` says (6-12).
  - After the block, the host table gets as many elements as the PL/SQL table has; the elements after them
    keep their values. Oracle Free gave this for Sample Program 9 (6-18 to 6-21): its last batch of 1 row left
    the 2 rows of the batch before.
  - A numeric host table is a table of NUMBER. A `PIC X` one is CHARF, which "can only be mapped to PL/SQL
    tables of type CHAR", or VARCHAR2 with `PICX=VARCHAR2` (6-11, Table 6-1). Against a table of VARCHAR2 with
    the default, Oracle Free gives ORA-06550 with PLS-00418, "array bind type must match PL/SQL table row
    type".
  - Dynamic SQL binds them so with `ARRAYLEN ... EXECUTE` (6-13).
  - Without it the block "will be executed multiple times", once for each element (6-13).
    - It runs as many times as the smallest table has, or `ARRAYLEN` says; each time takes its own elements.
    - What a time gives back goes to its elements.
    - An error stops it at that time. The elements of the times before keep what those gave back, as
      "processing stops at the row that caused the error" (7-6). Oracle Free gave ORA-00001 at the second
      time, with the row of the first inserted.
    - A scalar beside the tables is the point `USQ134` ([PREPARE](#prepare)).
    - `SQLERRD(3)` is not set, as after any block.
    - Test: tests/oracle/dynblock, the example of 6-13.
  - Tests: tests/oracle/calldemo (with `PICX=VARCHAR2`, as Sample Program 9 says) and calldemo-charf.
- A cursor variable (`SQL-CURSOR`) works with a database as with answers: a block of PL/SQL, or a procedure
  which it calls, opens it, and `FETCH` and `CLOSE` take it (6-23 to 6-25).
  - The block binds it as a REF CURSOR. After the block it is a cursor of the database, from which each
    `FETCH` gets its own rows, as from a cursor of the program.
  - `FETCH` gets one row, or into a host table as many rows as the table has. After the last row it gives
    NOT FOUND, and `SQLERRD(3)` counts all the rows so far (6-24, 7-6). `FREE` closes it too.
  - Refused: a block given a cursor variable which is still open, as it would be passed IN as well, which is
    not done yet. Close it first, as Sample Program 11 does.
  - Refused as without a database: a cursor variable in dynamic SQL (6-27).
  - Tests: tests/oracle/curvar (Sample Program 11 with its `OPEN_CUR`, then `OPEN :cv FOR` in the block) and
    oracle-refused/curvar-open.
- A universal ROWID (`SQL-ROWID`) is the text which the database gives for a ROWID. `SELECT ROWID INTO` and a
  block of PL/SQL set it, and `WHERE ROWID = :rid` sends it back, which the database converts (4-25, 4-26).
  - It works for a physical ROWID of a heap table and for a logical one of an index-organized table.
  - It is bound as any text is, of up to 32767 bytes, which PL/SQL takes as a `VARCHAR2`; a ROWID "requires
    from 18 to 4000 bytes" (Table 4-7 on 4-14, note 6). A bind of more than 32767 bytes is a `CLOB` in the
    SQL of a block, and Oracle Free 23 gives ORA-00932 for a ROWID into it.
  - Test: tests/oracle/rowid (static SQL, a block, and a block of dynamic SQL with the ROWID in `USING`).
- The descriptors of ANSI dynamic SQL and the SQLDA of Method 4 work with a database as with answers.
  - `DESCRIBE INPUT` and `DESCRIBE BIND VARIABLES` take the names from the text, as without one.
  - `DESCRIBE BIND VARIABLES` sets the tables as far as `SQLDNUM`: after the variables found the datatype code and the lengths of the names are 0 (11-11, Figure 11-5 on 11-23).
  - `DESCRIBE OUTPUT` and `DESCRIBE SELECT LIST` ask the database to describe the query without executing it
    (OCI describe only).
  - `USING DESCRIPTOR` sends the values of the items or buffers by their external datatype (Table 11-2
    on 11-12): as a NUMBER for NUMBER, INTEGER, FLOAT, VARNUM, DECIMAL and DISPLAY; as a text (VARCHAR2)
    for the character types, and for ROWID (11), whose text the database makes a ROWID (4-6, 4-7, 4-25);
    as a DATE for DATE (12), from its 7 bytes (4-4, Table 4-3); and as a RAW for RAW (23), LONG RAW (24),
    VARRAW (15) and LONG VARRAW (95), the bytes themselves (with the length field of VARRAW and LONG
    VARRAW). The host variable is that of the external datatype: by `EXEC SQL VAR`, or the COBOL datatype
    of Table 11-2 on 11-12 (PIC X(n) with its bytes in the format of the type, 4-4, 4-6 to 4-8: the
    ROWID as its text, 4-25, 4-26). With `TYPE_CODE=ANSI`, the negative of the Oracle code gives these
    types too (10-3).
  - `FETCH ... INTO DESCRIPTOR` and `FETCH ... USING DESCRIPTOR` get the rows, and NOT FOUND after the last one
    (11-27).
  - Tests: tests/oracle/ansidyn (Sample Program 12, 10-21 to 10-25), method4 (Sample Program 10, with an
    `UPDATE` of `INTEGER` binds) and descvals (ROWID, DATE, RAW, VARRAW and LONG RAW values, with a NULL).
- `FOR n` with a descriptor or an SQLDA, Oracle's bulk operations (10-7; "Using Host Tables with Method 4", 11-29
  to 11-33), takes n values of each item, one for each row:
  - `FOR n EXECUTE` of a prepared `INSERT`, `UPDATE`, `DELETE` or `MERGE` is one execution of n rows of binds,
    as with host tables (7-9 to 7-12). `SQLERRD(3)` is the rows processed.
  - `FOR n FETCH ... INTO DESCRIPTOR` and `FOR n FETCH ... USING DESCRIPTOR` get n rows. A last batch with fewer
    rows is "no data found", with `SQLERRD(3)` the rows so far, as with host tables (7-7, 8-6).
  - An indicator of -1 sends a NULL, and a NULL fetched sets the indicator to -1.
  - Tests: tests/oracle/ansifor and method4for (as the program DYN4INS, 11-29 to 11-31), with the database, with
    the answers and in Java.
- What `DESCRIBE` gives for each column, from the database:
  - TYPE: the code of Table 11-1 on 11-11, as the guides of 10.2 to 26 have it: `VARCHAR2` 1, `NUMBER` 2,
    `DATE` 12, `RAW` 23 and `CHAR` 96.
  - LENGTH and OCTET_LENGTH: the maximum length in bytes for `VARCHAR2`, `CHAR` and `RAW` (11-6, 10-12).
    A `NUMBER` has 22, which OCI describes it with (OCI Developer's Guide 19c, Table 8-13, `OCI_ATTR_DATA_SIZE`).
    A `DATE` has 7, "fixed at 7 bytes" (Table 4-1 on 4-2).
  - PRECISION and SCALE of a `NUMBER` as the database gives them: Oracle Free gave 0 and -127 for one
    without a precision.
    `SELDVLN` has them in its two low bytes (11-7), and INTERNAL_LENGTH has the same value as it (10-13).
  - NULLABLE and the NULL bit of `SELDVTYP` (11-15) as the database tells; NATIONAL_CHARACTER 1 for
    `VARCHAR2` and `CHAR`, 0 for the others (10-13).
  - `NCHAR` and `NVARCHAR2` of an ANSI descriptor: TYPE 96 and 1, LENGTH in characters, OCTET_LENGTH and
    INTERNAL_LENGTH in bytes, NATIONAL_CHARACTER 2 (Table 10-4 on 10-12, 10-13, Table 10-5). Oracle Free gave
    10 and 20 bytes for NCHAR(5) and NVARCHAR2(10), of AL16UTF16. Test: tests/oracle/ansinat.
  - CHARACTER_SET_NAME is not set, as no guide tells which name it has (10-13); GET of it is refused.
- Refused with a database, each with the pages checked:
  - `DESCRIBE` of `LONG`, `ROWID` and `LONG RAW`, whose length no guide tells (10-12, 11-6, 11-7, Table 4-1 on
    4-2), nor OCI (Table 8-13).
  - `FLOAT`, for which SQLPRC and SQLPR2 give different precisions (11-14, Table 11-4).
  - `NCHAR` and `NVARCHAR2` into the SQLDA of Method 4 (`DESCRIBE SELECT LIST`): NCHAR columns are an Oracle
    extension of ANSI dynamic SQL (10.4), and for Method 4 the guides tell `SELDVLN` in bytes for `CHAR` only
    (11-8). Checked: Pro\*COBOL Programmer's Guide 10.2, 23 and 26, chapter 11. Test:
    tests/oracle-refused/describe-nchar-method4.
  - The types which are not in Table 11-1, such as `TIMESTAMP`, `CLOB` and `BINARY_FLOAT`.
  - `DESCRIBE OUTPUT` with `TYPE_CODE=ANSI`: the code is that of ANSI "when ANSI type exists" (Table 10-3 on
    10-9), but no guide tells which one a `NUMBER`, a `CHAR` or a `DATE` column gets. Checked: Pro\*COBOL
    Programmer's Guide 10.2 to 26 (10-3, 10-9, 10-12); Pro\*C/C++ Programmer's Guide 19c (14.2, 14.4,
    14.5.3).
  - `FOR n OPEN` with a descriptor or an SQLDA, for n more than 1: each bind variable of the query would get n
    values, and what the query does with them no guide tells. `FOR` is not allowed in a `SELECT`, as "its
    meaning is unclear" (7-13), and for `OPEN` the guides tell only the size (10-7). Checked: Pro\*COBOL
    Programmer's Guide 10.2 (7-12, 7-13, 10-7, 11-29 to 11-33). Also `FOR` in a `FETCH` of a scrollable cursor.
  - A block of PL/SQL with a descriptor or an SQLDA.
  - Tests: tests/oracle-refused/describe-rowid, typecode-ansi and descriptor-for-open.
- A compiled program keeps the items which `SET DESCRIPTOR` gives (`DATA`, `INDICATOR`, `RETURNED_LENGTH`)
  at their addresses, for the statements after it (10-4, 10-5). Test: tests/compile/sql-ansi-descriptors-ibm.

Not yet, and refused with the reason: host tables in other statements than these, and the locators of LOBs
which are not got by `SELECT INTO` or `FETCH` (below).

Locators of LOBs with a database refer to the LOBs of the database (G 10.2, 13-5 to 13-19). Test:
tests/oracle/lob, which runs with the database and with the answers of lob.toml.

- `SELECT INTO` and `FETCH` get them, and more rows than one give SQL-02112, and no locator gets a LOB
  (Table 8-4): into a scalar when there are no host tables, and into a host table of locators, one LOB of a
  row for each element (7-5, 7-6, 13-6; tests/oracle/lobtab). A cursor which a program's `FETCH` gets into a
  locator is opened with that column as a locator.
- A host table of locators which a statement sends is one locator for each element, as the host tables of
  INSERT and UPDATE are (7-10; tests/oracle/lobtab). Its elements are the handles which `ALLOCATE :table`
  gives as far as `FOR` says, or for all of them (13-6).
- `ALLOCATE` gives a BLOB, CLOB or NCLOB which is empty on the database, and of no table (13-5), as the
  answers give it an empty LOB; `FREE` drops it.
- A statement sends a locator as the LOB of the database which it holds, or NULL of the type of the locator
  when it holds none (13-5, 13-8). `RETURNING ... INTO` a locator gets the LOB of the row (5-7, 13-5).
- The statements of LOBs work on the database: `DESCRIBE`, `READ`, `WRITE`, `WRITE APPEND`, `TRIM`, `ERASE`,
  `APPEND`, `COPY`, `ASSIGN`, `OPEN`, `CLOSE`, `CREATE TEMPORARY` and `FREE TEMPORARY`. They go through
  DBMS_LOB in blocks of PL/SQL, as the crate counts positions in a CLOB in UTF-16 units; `ASSIGN` is the
  assignment of PL/SQL, which copies a temporary LOB (13-9).
- An error of the database is the SQLCODE, where the answers refuse (the codes are below).
- Refused with the reason:
  - a host table of locators in a block of PL/SQL, as Table 6-1 of the Programmer's Guide 10.2 (6-11) has no
    PL/SQL table of LOBs, and a block of PL/SQL with a locator as a bind variable when the interpreter of
    PL/SQL executes it, as the LOB is that of the Pro\*COBOL locator of the description or of the database,
    not one which the interpreter holds (Pro\*COBOL binds a SQL-CLOB locator in a block: measured on Oracle Database
    Free 23.26.4, `DBMS_LOB.SUBSTR(:L, 10, 1)` reads its text, SQLCODE 0; 13-5 to 13-8);
  - the LOB Buffering Subsystem (`ENABLE BUFFERING`, `DISABLE BUFFERING`, `FLUSH BUFFER`; 13-7), as ODPI-C has no buffering.
- `FILE SET` is tested by tests/oracle/lobfile, which has a BFILE locator whose DIRECTORY is not an
  object of the database and whose file is not on the box: it checks what `FILE SET` and `DESCRIBE` give,
  and a BFILE which a statement sends, a query gets and `RETURNING ... INTO` gives.
- `LOAD FROM FILE` and `FILE CLOSE ALL` are tested by tests/oracle/lobload: the BFILE is `image.gif` of the
  DIRECTORY `CBL_LOB_DIR`, which `tools/oracle-db.sh` makes in the container, holding `HELLO`. It loads
  it into a BLOB, and into a CLOB: the database takes the bytes of the file as AL16UTF16 (below).

What Oracle Database Free 23 did through the `oracle` crate (OCI):

- Writing after the end fills the gap with spaces in a CLOB and zero bytes in a BLOB, as the answers do (13-10, 13-12).
- The errors which the manual names without their codes: TRIM to more than the length gives ORA-22926, a second
  OPEN ORA-22293, CLOSE of a LOB which is not open ORA-22289, and READ after the end ORA-01403. With a database
  these are the SQLCODEs, where the answers refuse. Through DBMS_LOB an offset of 0 gives ORA-21560; Cobaltite
  refuses an offset of 0 as the answers do. Test: tests/oracle/loberr, which has no toml and so is refused
  without the database.
- LOAD FROM FILE and COPY of an amount of 0 gave ORA-21560, from a BFILE opened or not or whose file does not exist,
  into a LOB opened READ ONLY or of a row not locked, and FILE CLOSE ALL in a session in which no BFILE was opened
  ORA-22289, as DBMS_LOB documents; the answers give the same ([LOBs](sql.md#lobs-of-procobol)). Test:
  `lob_points_measured_usq006_usq007_usq008`.
- A locator which `SELECT` got without `FOR UPDATE` could be written because an earlier `SELECT ... FOR UPDATE` of
  the same transaction had locked its row: the database looks at the lock of the row when the LOB is written,
  whichever statement took it, and gives ORA-22920 when none did (13-5; measured). The answers know only the
  statement which got the locator, so they refuse such a write. Tests: tests/oracle/loberr,
  `lob_points_measured_usq060_usq061`.
- The chunk size of a CLOB of a table was 8060. Test: tests/oracle/loberr.
- A temporary LOB can be bound in `INSERT ... VALUES`, which inserts its value. Test: tests/oracle/loberr.
- An empty NCLOB, which `ALLOCATE` gives, is `CAST(EMPTY_CLOB() AS NCLOB)`: `TO_NCLOB(EMPTY_CLOB())` is a
  temporary LOB, which `ISTEMPORARY` reports as one. Test: tests/oracle/lob.
- `LOAD FROM FILE` into a CLOB took the bytes of the file as AL16UTF16, pairs of bytes, big-endian: `AB`
  gave U+4142, `ABCD` U+4142 U+4344 and `HELLO` U+4845 U+4C4C, and a byte left over was dropped. The manual
  says that no character set conversion is made (13-14). Test: tests/oracle/lobload.

The sample programs of the Programmer's Guide 12.1 (in Japanese, the HTML in `reference/`) run with `run` against
Oracle Database Free in the test `samples_of_the_guide` of `apps/cobaltite-cli/tests/oracle.rs`, which
`tools/oracle-test.sh` runs. The test takes the programs from the guide, together with the tables DEPT and EMP
and their rows ("DEPT表およびEMP表のサンプル") and the packages of CALLDEMO.SQL and SAMPLE11.SQL. It makes them
again for the user SCOTT before each program; the samples log on as SCOTT/TIGER, which `tools/oracle-db.sh`
makes. It then compares what each program displays with `tests/oracle-samples/<name>.out`, typing
`<name>.in`. Without the guide the test fails and tells where it looked.

- Run, doing what Oracle does with the rows of the guide: 1, 2, 3, 6, 7, 8, 9, 10, 11 and 14. Sample 2 stops
  with ORA-01405 at TURNER, whose COMM is NULL in the guide and which it fetches without an indicator.
- 10 and 12 also with an INSERT, an UPDATE, a DELETE and a CREATE TABLE typed, compiled and in Java too: `OPEN`
  [executes them](#open-of-a-statement-which-is-no-query).
- Run up to what is refused:
  - 4, up to the display of an image. A LONG RAW longer than the host variable without an indicator is an
    error on 4-20 of the guide and not on 5-5.
  - 12 with a query, refused at `GET DESCRIPTOR` of PRECISION, which no `SET DESCRIPTOR` gave.
- One correction of the text: the guide sets the first comment lines of 1 and 4 without the six columns of the
  sequence area, so `*` is in column 1; the test puts them in column 7, as in the other samples.
- Refused: ORACON, with ORATHRD2, THREAD-1 and THREAD-2 of chapter 12, as they need `START` of a thread of
  Micro Focus, which is refused. The runtime contexts which they use are done (unit 9;
  [handles and runtime contexts](sql.md#handles-and-runtime-contexts-of-procobol)).
- Not run: Sample Program 5, an Oracle Forms user exit (13-9 of the 8.0.5 guide, 12-9 of 8.1.5; later guides
  have no Sample Program 5), and Sample Program 13, of which the guide gives only "See SAMPLE13.PCO in the demo
  directory" (2.4.1.2 "Nested Program Example", 2-20 of 12.2), no text.

### PREPARE

`PREPARE` has the database parse the text, so an error of the text is the error of `PREPARE`, before `EXECUTE` or `OPEN` (Pro\*COBOL Programmer's Guide 10.2, 9-4, 9-14, E-55).

| Text | `PREPARE` | `EXECUTE`, `OPEN`, `DESCRIBE` |
| --- | --- | --- |
| A query, INSERT, UPDATE, DELETE, MERGE | Its errors, such as -900, -904 or -942, with the offset in SQLERRD(5) | Executes, opens or describes it |
| A block of PL/SQL or `CALL` | Its errors, such as -6550. With place-holders only errors of syntax, as the database cannot tell the others without their values | The errors of names then |
| A data definition statement without place-holders, such as CREATE, DROP, GRANT or TRUNCATE | Executes it and commits, or gives its error (Precompilers 1.8, ch. 10; Pro\*COBOL 8.0.3, ch. 11) | The first `EXECUTE` or `OPEN` gives 0 and does nothing; a second one, or with MODE=ANSI the first one after `COMMIT` or `ROLLBACK`, is refused (`USQ122`, [unspecified](../../unspecified-behaviour.md)) |
| ALTER SESSION, ALTER SYSTEM, COMMIT, ROLLBACK and others | Only parses it | Executes it |
| Any, without a connection | -1012 | -1012 |
| After a `PREPARE` with an error | | -1003, "no statement parsed", SQLSTATE 24000 (Database Error Messages 19, 72-14), also where an earlier `PREPARE` of the same name was good |

- With `plsql = "mock"` or `"interpreter"`, a block of PL/SQL and CREATE or DROP of a PROCEDURE, FUNCTION or PACKAGE, and with `"interpreter"` also `CALL`, are not parsed at `PREPARE`: their errors come at `EXECUTE`. Without a connection they are -1012 too.
- `PREPARE` of the statement of a cursor which is open at another connection, and `OPEN` of such a cursor at another one, are SQL-02122, SQLSTATE 82117 (Database Error Messages 19, 154-3). With MODE=ANSI, ANSI14 and ANSI13 that `OPEN` is refused, as SQL-02117 fits too.
- `EXECUTE` or `OPEN` of a data definition statement at another connection than that of its `PREPARE` is refused: nothing executed it there (3-6). Prepare it at that connection.
- `EXECUTE`, `OPEN` or `DESCRIBE` of any other statement at another connection than that of its `PREPARE` is the point `USQ126`, refused by default. The connection is that of `AT`, whose host variable can have another value by then; one with only spaces is the default connection (E-56). Without a connection there it is -1012.
- With MODE=ANSI or ISO, `EXECUTE`, `OPEN` or `DESCRIBE` of a statement which is no query is the point `USQ127`, refused by default, once a transaction ended at its connection after its `PREPARE`: the guide says only of the other modes that no other `PREPARE` is needed (9-10). It is not asked of a query (C-6), nor with a Pro\*COBOL before 8.1 (8.0.5, 11-14).
  - What ends a transaction: `COMMIT`, `ROLLBACK`, a data definition statement (E-57), `REQUEST END`, a `COMMIT` which ends with ORA-02091, and a block of PL/SQL whose text has `COMMIT`, `ROLLBACK` or, after `EXECUTE IMMEDIATE`, a literal with one of them or a data definition statement, reached or not. A block or a subprogram declared in it with `PRAGMA AUTONOMOUS_TRANSACTION` ends only its own transaction, and that of the program goes on (PL/SQL Language Reference 19, chapter 6).
  - What is not seen: a `COMMIT` in a stored procedure, or in a text which a block has in a variable. The statement then runs without a warning.
  - It counts where the program of the `COMMIT` or that of the `EXECUTE` has MODE=ANSI, as no page says which one does.
- With RELEASE_CURSOR=YES, `EXECUTE`, `OPEN` or `DESCRIBE` of a statement which was executed after its `PREPARE` is the point `USQ129`, refused by default: from 8.1.6 on "the statement has to be prepared again before each execution" (9-4). With a Pro\*COBOL up to 8.1.5 it runs (8.1.5, 9-6).
  - The option counts which is in force at the `EXECUTE`, or at the `OPEN` of the cursor, also inline (14-6, 14-7, 14-26). A cursor releases its statement at `CLOSE`; an `OPEN` of the open cursor without `CLOSE` runs (C-6, C-8).
  - The end of the transaction counts as `CLOSE` where it closes the cursor: with MODE=ANSI or CLOSE_ON_COMMIT=YES, and in every mode for a cursor with `FOR UPDATE` or `CURRENT OF` (3-11, 3-12). An `OPEN` after a `COMMIT` in a loop is then the point too.
  - An `EXECUTE` or `OPEN` which ended with an error counts as well, as after ORA-00054: prepare the statement again before the next try.
  - HOLD_CURSOR=YES beside it changes nothing (Table C-1).
  - Static statements, cursors with their own query and `EXECUTE IMMEDIATE` run as without the option.
- `EXECUTE` and `EXECUTE IMMEDIATE` of a query are the point `USQ133`, refused by default, before anything is executed: the statement "must not be a query" (9-3, 9-6, 9-10), and no page says what it gives. Declare a cursor for the prepared statement, `OPEN` it and `FETCH` (9-14). With `--unspecified USQ133=unguaranteed` the query is executed, SQLCODE is 0 and its rows are discarded; with `FOR` or host tables it stays refused. An error of the `PREPARE` (-1003) and a connection which is not there (-1012) come first.
- `EXECUTE ... USING` with host tables beside single items is the point `USQ134`, refused before the run by default: they "must be either all scalars or all arrays" (E-30), and no page tells what `EXECUTE` does with both. Give a table for each, or single items. With `--unspecified USQ134=unguaranteed` it is one record, of the first element of each table. With `ARRAYLEN ... EXECUTE` single items are allowed (6-13).
- The text comes from a host variable, with its colon or without it ("`PREPARE S FROM MY-STMT` … is also correct", 9-14), or stands in the statement, with quotes or without them ("The quotes may be omitted", E-55): `PREPARE S FROM SELECT ENAME FROM EMP WHERE DEPTNO = :D`.
  - In a text without quotes `:D` is a place-holder, as in one with quotes (E-55), and gets its value from `USING`.
  - A name without a colon is refused with COMMON_PARSER=YES (11.2, 14-33). The text without quotes of `EXECUTE IMMEDIATE` is an INSERT, UPDATE or DELETE, or a block of PL/SQL (E-32): `EXECUTE IMMEDIATE BEGIN DELETE FROM T; END;`.
- `FETCH` and `WHERE CURRENT OF` of an open cursor are refused after its statement was prepared again, until an `OPEN` is good: the program has to open the cursor again (C-6). That holds for a `PREPARE` of the same text too.
- After an `OPEN` which ended with an error the cursor is not open, also where it was open before: `FETCH` and `CLOSE` are the point `USQ077`, and `CURRENT OF` is SQL-02118 (5-12).
- In Java, `PREPARE` uses the packages DBMS_SQL and DBMS_UTILITY, as JDBC cannot parse alone. It is refused where the user of the connection cannot call them.
- A `CALL` with a descriptor, and in Java each `CALL` with a value for an argument, asks the database by DBMS_SQL too: [a prepared CALL](#procobol-prepared-call).

**Programs this changes.** In earlier versions `PREPARE` only kept the text and gave 0. The examples are programs of `apps/cobaltite-cli/tests/oracle-statements/`, which show the new result.

| A program which | Old result | New result | What to do | Example |
| --- | --- | --- | --- | --- |
| looks at SQLCODE only after `EXECUTE` or `OPEN` | the error of the text there | -1003 there; the error of the text at `PREPARE` | Test SQLCODE after `PREPARE`, or have WHENEVER SQLERROR in force there | `PST194` |
| prepares a data definition statement and executes it later, or not at all | it ran at `EXECUTE`, or never | it runs at `PREPARE`, which commits the transaction | Prepare it where it is to run, or use `EXECUTE IMMEDIATE` | `PST187` |
| prepares a data definition statement once and executes it several times, such as a TRUNCATE in a loop | it ran each time | it runs once, at `PREPARE`; the program stops at the second `EXECUTE` (`USQ122`) | Prepare it each time, or use `EXECUTE IMMEDIATE` | `PST213`, `PST201` |
| prepares a text before the table it names is there, or before CONNECT | 0 | -942, or -1012 | Move the `PREPARE` after them | `PST184` |
| declares a cursor with `AT` for a statement which has no `DECLARE STATEMENT` with `AT` | the text ran at the connection of the cursor | the text is parsed at the default connection: -1012 or -942 there, and -1003 at `OPEN` | Add `EXEC SQL AT ... DECLARE ... STATEMENT`, which 9-21 requires | `PST214` |
| opens a cursor `AT` a host variable at another connection without `CLOSE` | 0 with MODE=ORACLE; -2117 with MODE=ANSI | -2122 with MODE=ORACLE; the program stops with MODE=ANSI | `CLOSE` the cursor first (3-6) | `PST212` |
| fetches a NULL into an ANSI descriptor | -1405 at `FETCH` | 0 at `FETCH`; -1405 at `GET DESCRIPTOR` without INDICATOR | Ask for INDICATOR in `GET DESCRIPTOR` ([descriptors](sql.md)) | `PST215` |
| fetches from an open cursor after its statement was prepared again | the rows of the old text | the program stops at the `FETCH` | `OPEN` the cursor again after `PREPARE` | `PST205` |
| changes a row by `WHERE CURRENT OF` a cursor whose statement was prepared again | the row of the old text | the program stops at the `UPDATE` or `DELETE` | `OPEN` the cursor and `FETCH` again after `PREPARE` | `PST217` |
| goes on after a second `OPEN` of an open cursor, also one with its own query, which ended with an error | `FETCH` gave the rows of the first `OPEN`; `CLOSE` gave 0 | the program stops at the `FETCH` or `CLOSE` (`USQ077`); `CURRENT OF` is -2118 | Test SQLCODE after `OPEN`; go on only after a good one | `PST219`, `PST218` |
| executes or opens a prepared data definition statement at another connection than its `PREPARE` | it ran there | the program stops at the `EXECUTE` or `OPEN` | Prepare it at that connection, or use `EXECUTE IMMEDIATE` with `AT` | `PST202`, `PST203` |
| prepares, at another connection, the statement of a cursor which is open | 0 | -2122; the cursor and its statement stay as they are | `CLOSE` the cursor first, or use another statement name | `PST191` |
| executes a prepared data definition statement after the end of a transaction, with MODE=ANSI or ISO | it ran at `EXECUTE` | it runs at `PREPARE`; the program stops at the `EXECUTE` (`USQ122`) | Prepare it again after the `COMMIT` (9-10), or use `EXECUTE IMMEDIATE` | `PST210` |
| executes a prepared data definition statement after the end of a transaction, with MODE=ANSI14 or ANSI13 | it ran at `EXECUTE` | it runs at `PREPARE`; the first `EXECUTE` gives 0 and does nothing | Prepare it where it is to run, or use `EXECUTE IMMEDIATE` | `PST314` |
| executes a statement again after `COMMIT` or `ROLLBACK` without another `PREPARE`, with MODE=ANSI or ISO, such as an INSERT in a loop | it ran | the program stops at the first `EXECUTE`, `OPEN` or `DESCRIBE` after the end of the transaction (`USQ127`) | `PREPARE` it again after each `COMMIT`, or give `--unspecified USQ127=unguaranteed`, with which it runs with a warning | `PST296`, `PST297`, `PST298` |
| executes a statement again, describes it after it was executed, or opens its cursor again after `CLOSE`, after a `COMMIT` or `ROLLBACK` which closed it, or after an `OPEN` with an error, without another `PREPARE`, with RELEASE_CURSOR=YES | it ran | the program stops at that `EXECUTE`, `DESCRIBE` or `OPEN` (`USQ129`) | `PREPARE` it again before each `EXECUTE` or `OPEN`, use RELEASE_CURSOR=NO, or give `--unspecified USQ129=unguaranteed`, with which it runs with a warning | `PST332`, `PST333`, `PST334`, `PST337`, `PST339`, `PST346`, `PST347`, `PST360`, `PST361` |
| goes on after a `COMMIT`, or another statement which commits, which ended with ORA-02091, "transaction rolled back" | cursors and LOB locators were used as if the transaction went on | they are as after `ROLLBACK`: with release 11.2 or later the program stops at the `FETCH` of a cursor WITH HOLD (`USQ077`), and at a statement with a LOB locator | Test SQLCODE after `COMMIT`; `OPEN` the cursor and select the LOB again | `PST317` |
| executes, opens or describes a statement at another connection than its `PREPARE`, as after a change of the host variable of `AT` | it ran there | the program stops there (`USQ126`) | `PREPARE` it at that connection, or give `--unspecified USQ126=unguaranteed`, with which it runs there with a warning | `PST280`, `PST291`, `PST281` |
| executes a query with `EXECUTE` or `EXECUTE IMMEDIATE` | 0 in Java, and with answers in every way; at a database `run` and compiled programs stopped with an error of the client | the program stops there (`USQ133`) | Use a cursor, or give `--unspecified USQ133=unguaranteed`, with which the query runs with a warning and its rows are discarded | `PST348`, `PST349`, `PST355`, `PST350` |
| reads the elements of an SQLDA after `SQLDFND`, up to `SQLDNUM`, after `DESCRIBE BIND VARIABLES` | they kept what the program had put there | datatype code and lengths of the names are 0 (11-11, 11-23) | Set them after the `DESCRIBE`, not before it | `PST367` |
| opens a cursor for a prepared statement which is no query | the program stopped at a database; with answers it took one with `rows` | the statement runs ([below](#open-of-a-statement-which-is-no-query)); with answers it takes the one for the statement | Nothing at a database; with answers give `row-count` for the statement | `PST195` |

`PST194` shows `not prepared`:

```cobol
           EXEC SQL PREPARE S1 FROM
             'DELETE FROM NO_SUCH_TABLE' END-EXEC.
           IF SQLCODE < 0
             DISPLAY "not prepared"
           ELSE
             EXEC SQL EXECUTE S1 END-EXEC
           END-IF.
```

`PST213` empties the table each time:

```cobol
           PERFORM 2 TIMES
             EXEC SQL INSERT INTO CBL_PS213 VALUES (1, 'a')
               END-EXEC
             EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS213'
               END-EXEC
           END-PERFORM.
```

`PST297` prepares the statement again after each `COMMIT`, as MODE=ANSI needs:

```cobol
           PERFORM 2 TIMES
             EXEC SQL PREPARE S1 FROM
               'INSERT INTO CBL_PS297 VALUES (1, ''a'')' END-EXEC
             EXEC SQL EXECUTE S1 END-EXEC
             EXEC SQL COMMIT END-EXEC
           END-PERFORM.
```

With the `PREPARE` before the loop the program stops at the second `EXECUTE` (`PST296`): "as COMMIT ended the transaction after the PREPARE of S1". With `--unspecified USQ127=unguaranteed`, or `rules = { USQ127 = "unguaranteed" }` under `[unspecified]` in `cobaltite.toml`, it runs, and both rows are there (`PST298`).

`PST212` opens the same cursor at two connections:

```cobol
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE C1 CURSOR FOR SELECT 1 FROM DUAL
             END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE "DB2" TO DBN.
           EXEC SQL OPEN C1 END-EXEC.
```

### OPEN of a statement which is no query

`OPEN` of a cursor for a prepared statement which is no query executes that statement, as `EXECUTE` does (Pro\*COBOL Programmer's Guide 10.2, 11-22, 11-25). Sample Programs 10 and 12 of the guide use it for any statement typed.

- The host variables or the descriptor of `USING` are those of the statement.
- SQLCODE and `SQLERRD(3)`, the rows processed, are those of the statement; `DESCRIBE SELECT LIST` finds 0 items (11-25).
- Each `OPEN` executes it again; `CLOSE` gives 0.
- After `PREPARE` of a data definition statement, which executes it, the first `OPEN` does nothing more, and a second one is refused as a second `EXECUTE` is.
- `FETCH` of such a cursor is refused, as no page says what it gives.
- With the answers of a description it takes the answer for the statement, with `row-count`, not one with `rows`.

<a id="procobol-prepared-call"></a>

### A prepared CALL

A `CALL` in the text of `PREPARE` or `EXECUTE IMMEDIATE` is the `CALL` of `EXEC SQL` (Pro\*COBOL Programmer's Guide 10.2, 6-16). What the routine gives a parameter OUT or IN OUT, and the value of a function with `INTO`, goes to the host variable of `USING` (9-22). `OPEN` of its cursor does the same (11-22).

```cobol
01 RATE-NO PIC S9(4) COMP VALUE 7.
01 RATE PIC S9(3)V99 COMP-3 VALUE 0.
01 RATE-I PIC S9(4) COMP.
01 SHOWN PIC Z9.99.
01 STMT PIC X(40).
PROCEDURE DIVISION.
    MOVE "CALL SET_RATE(:NO, :NEW)" TO STMT.
    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
    EXEC SQL EXECUTE S1 USING :RATE-NO, :RATE:RATE-I END-EXEC.
    IF SQLCODE = 0 AND RATE-I = 0
        MOVE RATE TO SHOWN
        DISPLAY SHOWN.
    STOP RUN.
```

- With a database the program shows ` 1.08` when `SET_RATE` gives its second parameter 1.08.
- With `plsql = "interpreter"` the procedure is one which the program created.
- With the answers of a description, `sets` has what comes back, by the name of the host variable or of the place-holder:

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "CALL SET_RATE(:NO, :NEW)"
sqlcode = 0
sets = { RATE = 1.08 }
```

What is refused, and what to write in its place:

| Case | Message | Write |
| --- | --- | --- |
| a host table in `USING`, with a database or the interpreter | `and blocks of PL/SQL; for a CALL write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| a descriptor or an SQLDA, with a database or the interpreter, where a parameter is OUT or IN OUT, or with a database where it does not tell it; before the `CALL` runs | `a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING` | `USING :V:I` |
| with a database, a `CALL` whose text has a function which only SQL has, as `DECODE`, with a descriptor, also where all parameters are IN; before the `CALL` runs | `a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and name the host variables in USING` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` and `USING :V:I` |
| with a database, the same, with a NULL text or a short `VARRAW` in `USING`, static or prepared; before the `CALL` runs | `whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| answers: host variables, a descriptor or an SQLDA in `USING`, and only `other-sql`; also where all parameters are IN | `the description of the input has no answer for` | an answer, as above; for a descriptor or an SQLDA without `sets` |
| Java with a database: a `PIC X` with PICX=CHARF for a parameter OUT or IN OUT; static too | `for which the JDBC driver has no CHAR bind of a size in bytes; write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| Java with a database: a value for a parameter which the database does not tell; static too | `which the database does not tell, as where the user may not call DBMS_SQL: write the block BEGIN ...; END; in its place` | the same |
| Java with a database: a value for a parameter of a `CALL` whose text has a function which only SQL has, as `DECODE`; static too | `which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| Java with a database: a `PIC X` with PICX=CHARF for a parameter of such a `CALL`; static too | `write the function in PL/SQL, as CASE for DECODE, and write the block BEGIN ...; END; in its place` | `EXECUTE BEGIN P(CASE WHEN 1 = 1 THEN 2 END, :A); END; END-EXEC.` |
| the database did not compile the `CALL` when it was asked, but executed it | `as the database compiled it when it ran, but not when it was asked` | the same; with a descriptor `USING :V:I` |

- The database is asked with `DBMS_SQL.PARSE`, which compiles the `CALL` and does not execute it: before a `CALL` with a descriptor, and in Java before each `CALL` with a value for an argument. A user who may not call DBMS_SQL gets the refusals above.
- With a database, a `CALL` whose text has a function which only SQL has, as `DECODE`, `DUMP` or `VSIZE`, is no block of PL/SQL: the question has PLS-00204 and tells no parameter. Parsing the `CALL` itself does not tell them either. It is therefore refused before the `CALL` runs where its parameters must be known: with a descriptor, in Java with a value or a `PIC X` with PICX=CHARF, and with a NULL text or a short `VARRAW` in `USING`. Write the function in PL/SQL, as `CASE` for `DECODE`; then the question compiles and the `CALL` runs. With `plsql = "interpreter"`, such a `CALL` runs and gives its ORA-06550 PLS-00204 (SQLCODE -6550): the question of PLS-00204 is only the database's.
- With a host table in `USING`, answers and only `other-sql`, the table stays as it was, and SQLCODE is that of `other-sql`.

Programs whose result changes:

| A program which | Old result | New result | What to do |
| --- | --- | --- | --- |
| with a database, executes a prepared `CALL` whose procedure gives a value | the item kept its value, SQLCODE 0 | the item has the value; NULL without an indicator is SQLCODE -1405 | Give an indicator where it can be NULL |
| does so, or `EXECUTE IMMEDIATE 'CALL ...'`, with `plsql = "interpreter"` and without `connect` | an answer or `other-sql` stood for it | the procedure runs, and its errors come; one which the program did not create is -6576 | Create the procedure in the program, or take `plsql = "mock"` for the answers |
| executes a prepared `CALL` with host variables, a descriptor or an SQLDA in `USING`, not host tables, and has only `other-sql` | SQLCODE of `other-sql` | the run stops: no answer | Add an answer: with `sets` for host variables, without it for a descriptor or an SQLDA |
| executes a prepared `CALL` which gives a VARYING, or a `VAR ... IS VARCHAR`, more characters than its length field had | the value was lost | the run stops, `USQ096` | `MOVE` the declared length to the length field before it |
| gives one item for two parameters OUT of a prepared `CALL`, which give it different values | the values were lost | the run stops, `USQ125` | Give each an item of its own |
| executes a prepared `CALL` with a descriptor or an SQLDA, by `EXECUTE` or `OPEN`, with a database or the interpreter, and the procedure gives a value | nothing came back | it stops before the `CALL` | Name the host variables in `USING` |
| executes a prepared `CALL` with a host table, by the interpreter without `connect` | the procedure did not run | it stops | `BEGIN P(:A); END;` |
| with a database, executes a `CALL` whose text has a function which only SQL has, as `DECODE`, with a descriptor (also where all parameters are IN), or in Java with a value or a `PIC X` with PICX=CHARF | it ran | it stops before the `CALL` | Write the function in PL/SQL, as `CASE` for `DECODE`, and name the host variables in `USING`; in Java write `CASE`, and the block for a `PIC X` with PICX=CHARF |
| with a database, gives a NULL text or a short `VARRAW` to a parameter of a `CALL` whose text has a function which only SQL has, as `DECODE` | it ran; a NULL text got blanks, or a short `VARRAW` stopped with `USQ078` in a static `CALL` | it stops before the `CALL` | Write the function in PL/SQL, as `CASE` for `DECODE` |
| is translated to Java, and gives a value to a parameter IN of a `CALL`, or gets NULL from one OUT into an item which has a value; static too | it stopped after the `CALL` had run | it goes on | Translate it again |
| is translated to Java, has a value in the item of a parameter OUT of a `CALL`, and its user may not call DBMS_SQL | it ran | it stops before the `CALL` | `BEGIN P(:A); END;`, or give the user the right |
| executes a prepared `CALL` with a descriptor, with such a user | it ran, and what came back was lost | it stops before the `CALL`, also where all parameters are IN | Name the host variables in `USING`, or give the right |

Tests: `the_guide_of_a_prepared_call`, `a_prepared_call_with_answers_6_16_9_22`, `a_prepared_call_by_the_interpreter_6_16_9_22`, `a_prepared_call_with_the_database_6_16_9_22`, `parameters_of_a_call_which_the_database_does_not_tell_9_23`.

### The tests with a database

The interpreter and compiled programs need the cargo feature `oracle`, and Oracle Instant Client when they
run. `tools/oracle-test.sh` starts Oracle Database Free in a container and runs the programs of
`apps/cobaltite-cli/tests/oracle` with it, interpreted and compiled, and with their answers instead of it:
each does the same. A program without answers is of what only the database decides, and is refused without
it. The container is one of that run, on a free port; with `COBALTITE_ORACLE_KEEP=1` it is `cobaltite-oracle`, which stays for the next run. It also runs the cases of the
interpreter of PL/SQL with Oracle. `tools/oracle-db.sh` alone starts the database and keeps it (container
`cobaltite-oracle`): Oracle Database Free 23.26.4, by a fixed image, as the cases were measured with it. The
full merge test runs the same tests with the same databases, but starts `cargo` itself and not this script.

A database in JA16SJIS is a second container, for `tests/oracle_sjis.rs`: `COBALTITE_ORACLE_CHARSET=JA16SJIS
bash tools/oracle-db.sh` builds its image from oracle/docker-images the first time on a machine (some 30 to 40
minutes; the image of gvenzl has AL32UTF8 only) and keeps the container `cobaltite-oracle-ja16sjis` on port
1522, in `COBALTITE_ORACLE_JA16SJIS`. `tools/oracle-test.sh` starts it too with `COBALTITE_ORACLE_JA16SJIS=start`;
without that database those tests are skipped.

`tools/oracle-test.sh` gives each suite databases (PDB) of its own in these containers, so no suite and no other run meets its tables. Several runs can use the same containers at once.

| Suite | Tests | Databases |
| --- | --- | --- |
| `plsql` | the cases of `cobaltite-description` | AL32UTF8, JA16SJIS |
| `oracle` | `apps/cobaltite-cli/tests/oracle.rs` | AL32UTF8, JA16SJIS |
| `sjis` | `apps/cobaltite-cli/tests/oracle_sjis.rs` | JA16SJIS |
| `settings` | `apps/cobaltite-cli/tests/settings.rs` | AL32UTF8 |

- `tools/oracle-pdb.sh` makes them before the tests, each with the users COBALTITE and SCOTT, and drops them after, also when a test fails. One takes about 8 seconds; the first on a new machine up to 2 minutes.
- The name of a database has the process of its run. A database whose process is gone was left by a lost run, and the next run drops it; those of a run that lives stay.
- Oracle Database Free holds 18 such databases (MAX_PDBS), one of them FREEPDB1. A run that finds too few places waits up to 20 minutes for them (`COBALTITE_ORACLE_PDB_WAIT`), then fails and names the databases that are there.
- `COBALTITE_ORACLE_SUITES="plsql settings"` runs only those suites.
- The suites run one after another, each with at most 12 tests at once and 6 programs at once in a test, unless `RUST_TEST_THREADS` and `COBALTITE_TEST_JOBS` are set.
- `tools/oracle-pdb-test.sh` tests this with a container that runs.
- `tools/oracle-db.sh` alone gives FREEPDB1, which all who use it share.

`COBALTITE_ORACLE_SLOT` chooses one of two sets of containers, for more databases at once. The images are shared, so the second set builds nothing.

| Slot | Containers | Ports |
| --- | --- | --- |
| `task` (default) | `cobaltite-oracle`, `cobaltite-oracle-ja16sjis` | 1521, 1522 |
| `merge` | `cobaltite-oracle-merge`, `cobaltite-oracle-merge-ja16sjis` | 1531, 1532 |

Each instance gets at least 400 PROCESSES (`COBALTITE_ORACLE_PROCESSES`), so that the tests running at once are not refused a CONNECT. The images have 200, and about 90 of them are background processes. When all are taken, the listener refuses CONNECT with TNS-12516; the program then goes on without a connection, and its next statement fails with ORA-01012. This happened in the merge test, on a loaded machine (measurements and sources in [the evidence](../../evidence/README.md#oracle-test-databases-connect-refused-under-load-ora-01012-after-it-t0582-2026-12-25)).

- `tools/oracle-db.sh` writes PROCESSES into the spfile and starts the instance again, once for each container; the container keeps the value. It refuses this while a test run has databases there or a user of the tests is connected.
- `tools/oracle-test.sh` ends with the TNS refusals that the listeners logged during its run, and the most processes and sessions each instance has had since it started; other runs on the same containers count there too. It reports only on the containers of its slot that run on the machine, and the report never stops the run or changes its exit code.

The tests of the database run at once, not one after another. Each program of `tests/oracle` makes and drops
its own tables (`CBL_...`), and the tests that run the programs do them on up to 6 threads (`COBALTITE_TEST_JOBS`), the programs
which share a table (`nothing` and `nothing-ansi`) one after the other. `with_the_database_and_with_the_answers`
and `in_java_with_the_database` run the same programs as user COBALTITE and wait for each other: that user
stays, as `loop` and `tables` print the name of its schema in an error of the database
(`COBALTITE.CBL_EMP_PK`).

Measured on the EC2 build machine:

- Before, a program at a time, 330 s: `in_java_with_the_database` 162 s,
  `with_the_database_and_with_the_answers` 131 s, `refused_with_the_database` 21 s, `samples_of_the_guide`
  9 s, `host_length_with_the_database` 2.5 s, the cases of `cobaltite-description` 2 s.
- Now, all at once: `apps/cobaltite-cli/tests/oracle` 24–30 s, the cases of `cobaltite-description` 1 s.

### Rows fetched ahead

With a database, `OPEN` fetches rows ahead as `PREFETCH` says (Programmer's Guide 10.2, 5-13, 14-26). The program gets the same rows in the same order, but the error of a row, such as a division by zero in the query, comes with the statement which fetches its batch, and the rows of that batch are lost. The next `FETCH` is ORA-01002.

| `PREFETCH` | `OPEN` fetches | An error of row 1, 2, 3, 4 comes at |
| --- | --- | --- |
| 1, the default from release 8.1 on | row 1 | `OPEN`, second `FETCH`, second `FETCH`, fourth `FETCH` |
| 0, and always with release 8.0 | no row | the `FETCH` of the row |
| n | rows 1 to n, then n + 1 with each `FETCH` which finds none left | |

- The warning of NULLs which a group function left out (SQLWARN2) comes in the same way, at the first `FETCH` from the batch; where the database makes all groups before the first, as for `GROUP BY` with `ORDER BY`, at the first `FETCH`.
- `NEXTVAL` in the select list advances the sequence for the rows fetched ahead as well, also for those which no `FETCH` gets.
- `FETCH` into host tables, columns of type LONG or LOB, `SELECT INTO` and cursor variables fetch nothing ahead.
- Nothing is fetched ahead for a cursor `FOR UPDATE`, or one which `CURRENT OF` names, whatever `PREFETCH` says: the error of a row comes at the `FETCH` of that row, and no row is given after the transaction ended (3-16). An error in its `WHERE` comes at `OPEN`, which locks the rows.
- **Programs this changes:** in earlier versions `OPEN` gave 0 and each `FETCH` the error of its own row, by `run` and compiled; in Java `OPEN` had that of the first row. A program which expects the error of the first row at `FETCH` gets it at `OPEN`, and the cursor is then not open. If the program does not test SQLCODE after `OPEN`, it stops at its next `FETCH` or `CLOSE` of the cursor, the point [`USQ077`](../../unspecified-behaviour.md#points-of-exec-sql), with the cause in the message:

  ```text
  not supported: FETCH C1 INTO :K, as the cursor C1 is not open: its OPEN, which fetches rows ahead and has their errors, ended with ORA-01476 (PREFETCH=1, 14-26; test SQLCODE after OPEN, or set PREFETCH=0): a program cannot fetch from a closed cursor ...
  ```

  Test SQLCODE after `OPEN` as well, or turn the option off, so that the `FETCH` has the error: with `--precompiler-option PREFETCH=0`, or in the source before the `OPEN` (5-13):

  ```cobol
             EXEC ORACLE OPTION (PREFETCH=0) END-EXEC.
  ```

  `--unspecified USQ077=unguaranteed` goes on instead, with ORA-01001 at the `FETCH` and 0 at the `CLOSE`.

- Where no page tells how many rows are fetched ahead, an error of a row is the point [`USQ121`](../../unspecified-behaviour.md#points-of-exec-sql): with a scrollable cursor, with `MEMFORPREFETCH` other than 0, and with a cursor which has both `FETCH` for one row and `FETCH` for host tables, or none in the program. The program stops at the `FETCH` of the row; `PREFETCH=0` settles it, and `--unspecified USQ121=unguaranteed` gives the error to that `FETCH`.
- The guides tell that `OPEN` fetches n rows (5-13, 14-26). Measured only, with Oracle Database Free 23.26.4 and its client (design/probes/procobol-sqlca), are the n + 1 rows of each later batch, which statement gets the error or the warning of a row, the rows which are lost with it, and the `NEXTVAL` of rows which no `FETCH` gets.
- Tests: `rows_which_an_open_fetches_ahead_14_26_5_13_usq121`, `no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`, `a_cursor_for_update_is_answered_by_the_database_3_16`, tests/oracle/sqlrows.

## Databases of COBOL

Which of these a program reaches is told by its precompiler, not by its dialect: see [precompilers.md](../../execution/precompilers.md).

What COBOL programs commonly use for data, how they reach it, and its procedural language, if it has
one:

| Database | How COBOL reaches it | Procedural language |
|---|---|---|
| Oracle | Pro\*COBOL (`EXEC SQL`) | PL/SQL |
| Db2 for z/OS and Db2 LUW | SQL precompiler for COBOL | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL by OCESQL; ODBC or JDBC | PL/pgSQL (also other PL/\*) |
| MySQL, MariaDB | OCESQL; ODBC or JDBC | stored programs (SQL/PSM style) |
| SQL Server, Sybase | Micro Focus OpenESQL (ODBC), T-SQL dialect | T-SQL |
| SQLite | GnuCOBOL and others by an SQL interface or an extension | none of its own |
| IMS | DL/I calls of COBOL | none (DL/I, not SQL) |
| IDMS | DML of the IDMS COBOL dialect | none (its DML) |
| VSAM under CICS; Micro Focus, ACUCOBOL-GT Vision and RM/COBOL files | file I/O and runtime calls | none |
| Fujitsu NetCOBOL, Hitachi COBOL2002 | ODBC or JDBC to the databases above; Hitachi also HiRDB | of the database |

Cobaltite's interpreter of PL/SQL covers only Oracle's PL/SQL, the blocks of Pro\*COBOL. It does not
execute the procedural languages of the other databases: Db2 SQL PL and Informix and Teradata SPL
are their own languages; T-SQL through OpenESQL is the SQL of Micro Focus's OpenESQL (see
"OpenESQL" below); PostgreSQL PL/pgSQL and MySQL stored programs are not interpreted by Cobaltite;
and ISO/IEC 9075-4 (SQL/PSM), the standard's procedural language, is none of them as such.

For a general tool which reads, runs and tests COBOL programs from many places, the order of those
to support, by what COBOL programs use:

1. Oracle PL/SQL (Pro\*COBOL): the interpreter here, with procedures, functions, packages, cursors,
   collections and static SQL of blocks.
2. Db2 SQL PL (Db2 for z/OS and Db2 LUW): the first SQL database of mainframe COBOL; compound
   statements, handlers, cursors and dynamic SQL are close to PL/SQL, but the semantics, SQLCODE
   and SQLSTATE are Db2's, so it is an interpreter of its own, not one more mode of the PL/SQL
   interpreter.
3. Micro Focus OpenESQL, its options, and the T-SQL which SQL Server takes: this is the
   precompiler's SQL and statements (see "OpenESQL" below), not a procedural language; a T-SQL
   interpreter only for the procedures which COBOL calls (variables, IF and WHILE, TRY/CATCH,
   functions, temporary tables), as far as measurements ask for it.
4. Informix SPL (ESQL/COBOL): the stored procedures of Informix, kept in older financial systems.
5. PostgreSQL PL/pgSQL, then the stored programs of MySQL and MariaDB: rare in COBOL, mostly in
   migrations to open-source databases.
6. ISO/IEC 9075-4 (SQL/PSM): no database runs it as it is; it is the standard's reference only.
7. IMS DL/I, IDMS DML, and the files of VSAM and the vendors (Micro Focus, ACUCOBOL-GT Vision,
   RM/COBOL): not procedural languages; a general tool needs their calls, DML dialect and file
   semantics, which the sections of CICS and IMS and of the input describe.

The Pro\*COBOL frame (host variables, SQLCA, answers, embedded SQL) is shared; each procedural
language has its own crate, following the manual and the error codes of its database. Oracle
Database Free 23.26.4 is the database used here for checking; PostgreSQL and MySQL/MariaDB can be
run as open databases; Db2, SQL Server, Informix and the mainframe systems are followed by their
manuals, error codes and samples of real programs.
