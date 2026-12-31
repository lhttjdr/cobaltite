# The interpreters of PL/SQL and T-SQL

English · [简体中文](../../zh/using/input/interpreters.md) · [日本語](../../ja/using/input/interpreters.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

## The interpreter of PL/SQL

PL/SQL is Oracle's own name for its procedural SQL, not a generic term; `plsql = "interpreter"`
here is for Oracle's PL/SQL only. The SQL standard's procedural language is SQL/PSM (ISO/IEC
9075-4); other databases have their own names:

- PostgreSQL: PL/pgSQL (also PL/Python, PL/Perl, PL/Tcl and others, PL/*);
- SQL Server and Sybase: T-SQL, whose stored procedures are part of the language;
- Db2: SQL PL; MySQL and MariaDB: stored programs (stored routines), in SQL/PSM style;
- Informix: SPL (with SQL/PSM too); Teradata: SPL; SAP HANA: SQLScript; Snowflake: Snowflake
  Scripting; BigQuery: GoogleSQL scripting.

With `plsql = "interpreter"` Cobaltite's own interpreter (crates/cobaltite-plsql) executes the blocks of
PL/SQL instead of the database:

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- Only then: without `[database]`, or with another `plsql`, a block goes where any statement goes (to the database with `connect`, to the answers without).
- With `connect` the other statements go to the database; without it the answers of the file have them.
- The interpreter is of the version of `kind`, not of the release of Pro\*COBOL. It is for 19, 21, 23 and
  26: the texts of 19 and 21 are those of their error help pages and of Database Error Messages of each, and
  those of 23 and 26 are measured on Oracle AI Database 26ai Free (23.26.4)
  ([evidence.md](../../evidence/plsql.md#plsql-versions)). `kind` without a version, or with another one, is refused with
  the versions it is for. For 19, the extended iterators of `FOR` and `OTHERS` of a qualified expression,
  which came with 21c, are refused.
- Static SQL in a block goes the same way, to the database or to the answers (below).
- Stored procedures, functions and packages (CREATE [OR REPLACE] PROCEDURE, FUNCTION, PACKAGE and
  PACKAGE BODY, and DROP, of Pro\*COBOL 6-16) are kept in the session of the connection: the blocks
  call them, and CALL of SQL runs one, also in dynamic SQL ([a prepared CALL](databases.md#procobol-prepared-call)); their statements of SQL go as a block's do. Overloads of a block or a package are
  resolved by the types of the arguments ([evidence.md](../../evidence/plsql.md#plsql-stored),
  [evidence.md](../../evidence/plsql.md#plsql-overloads)). NOCOPY, AUTHID and clauses of CREATE other than OR
  REPLACE and EDITIONABLE are refused.
- Only the units which the program itself creates are there. The use of one which only the database has, or its DROP, is refused with its name: `…, which the database has and the interpreter of PL/SQL does not`. The same goes for CREATE OR REPLACE of such a unit; a CREATE without OR REPLACE, or of another kind, is ORA-00955, as is one with the name of a table or another object of the schema. `plsql = "database"` runs such a block.
- A procedure, function or package has its name alone: CREATE OR REPLACE with other parameters replaces it, and one of another kind is ORA-00955.
- CREATE and DROP commit what was before them in the database of `connect`, also when they fail, but not without a name (ORA-04050).
- A unit which does not compile is there, as in Oracle: CREATE ends with a warning ([SQLWARN5](sql.md)), a CALL of it is ORA-06575 and its use in a block PLS-00905. USER_ERRORS does not have its errors, as the database does not have the unit. The use of a package whose body is missing or does not compile is refused. EXECUTE IMMEDIATE of a CALL of a unit which the program created runs it; inside a block such an EXECUTE IMMEDIATE is refused, and the unit is called in the block itself.
- A block which ends with an error, or is refused, leaves nothing of what it changed in the database of `connect` since its last COMMIT or ROLLBACK, as in Oracle. The same holds for a CALL and for a block of EXECUTE IMMEDIATE, but no manual tells what a CALL gives whose subprogram ends with a NO_DATA_FOUND which no handler took. This is the point `UPL003`, which is refused; `--unspecified UPL003=measured` takes it as Oracle Database Free 23.26.4 does: no error, its changes stay and its host variables get no value. The interpreter sets savepoints named `COBALTITE$BLOCK1` and so on for it ([evidence.md](../../evidence/plsql.md#plsql-transactions)). Where a procedure of the database which EXECUTE IMMEDIATE calls has a COMMIT, a block which fails after it is refused with both errors (ORA-01086), and what it changed after the COMMIT stays until the program does ROLLBACK.
- Conversions without a format go by the session ([evidence.md](../../evidence/plsql.md#plsql-territories)):
  - With `connect` its date and timestamp formats, decimal character, currency, first day of the week and time zone are those of NLS_LANG and of ALTER SESSION, by the program or by EXECUTE IMMEDIATE in a block.
  - Without `connect` they are those of the territory of NLS_LANG; without NLS_LANG those of AMERICA. What a manual gives is taken: the formats and characters of AMERICA, the decimal character and group separator of JAPAN and GERMANY, the currency symbol and first day of the week of GERMANY, and the decimal character of FRANCE.
  - The others are the point `UPL004`, which is refused: the date and timestamp formats of every territory but AMERICA, the first day of the week of AMERICA (`TO_CHAR(D, 'D')`), and everything of CHINA and UNITED KINGDOM. `--unspecified UPL004=measured` takes those of Oracle Database Free 23.26.4, with a warning. For any other territory a conversion which needs them is refused at every level.
  - Without `connect` such a conversion is also refused after an ALTER SESSION of an NLS parameter or of TIME_ZONE, as nothing tells the settings then. EXECUTE IMMEDIATE of such a statement in a block, or of a CALL of DBMS_SESSION, is refused.
  - Refused: names of months and days, AM and AD in a date language other than AMERICAN; NLS_COMP and NLS_SORT which compare texts by a language; a calendar other than GREGORIAN; and CHAR or VARCHAR2 with NLS_LENGTH_SEMANTICS = CHAR.
  - DATE and TIMESTAMP columns of the database go into variables whole, with time and century; into a VARCHAR2 by the format of the session. A date before the year 1 is refused.
  - A column WITH TIME ZONE or WITH LOCAL TIME ZONE comes as text in the format of the session (NLS_TIMESTAMP_TZ_FORMAT, NLS_TIMESTAMP_FORMAT). Into a DATE or TIMESTAMP variable it is refused where this format has no year with its century and era (SYYYY; YYYY is the same for 44 and 44 BC), or lacks another part of the value, as the default formats do; so is RETURNING INTO a TIMESTAMP variable. SYSTIMESTAMP and CURRENT_TIMESTAMP alone in the list are taken, as their century is known, but not in a query with UNION, INTERSECT, MINUS or EXCEPT. Use TO_CHAR with a whole format in the query, or `ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF TZR'`.
  - Messages of errors are in English, whatever NLS_LANGUAGE is.
- Who is affected: a program with `plsql = "interpreter"` which relied on one of these. "Before" is what a version without the rule gives.

  | The program | Before | Now | What to do |
  | --- | --- | --- | --- |
  | creates a procedure or function again with other parameters | CREATE OR REPLACE added an overload | it replaces the first; a call with the old parameters is PLS-00306 (SQLCODE -6550) | give them two names, or put them in a package |
  | creates a unit which does not compile | CREATE ended with SQLCODE -6550 | SQLCODE 0 with SQLWARN5 `W`; a CALL is ORA-06575 | test SQLWARN5 |
  | does CREATE or DROP of a unit with changes not committed | the changes stayed open | they are committed; a ROLLBACK after it does not undo them | CREATE and DROP before the changes |
  | has NLS_LANG with a territory other than AMERICA, or ALTER SESSION, and converts without a format | the formats of AMERICA | those of the session; without `connect` refused where no manual tells them (`UPL004`) | TO_CHAR and TO_DATE with a format, or `measured` |
  | has no `connect` and no NLS_LANG, or AMERICA, and uses the format element D | 1 for Sunday | refused (`UPL004`) | `measured`, or `connect` |
  | has a CREATE whose last END has no `;` | the `;` was added | a unit which does not compile: SQLWARN5 `W` | write `END;` |
  | creates a unit whose name the schema of `connect` has | the interpreter had its own | ORA-00955; with OR REPLACE of the same kind refused | another name, or `plsql = "database"` |
  | CALLs a procedure which NO_DATA_FOUND ends | SQLCODE -1403, and its changes stayed | refused (`UPL003`) | handle it in the procedure, or `measured` |
  | gets a column with a time zone in a TIMESTAMP or DATE variable, with `connect` | the century could be wrong | refused where the format of the session leaves out a part | TO_CHAR in the query, or a format with SYYYY |
  | has a host variable in USING IN OUT of EXECUTE IMMEDIATE, or a bind variable there in the text of another one | it got the new value; Oracle Database Free leaves the old one | refused (`UPL005`) | a variable of the block in USING, then `:H := V;`; or `measured` for the old value, `unguaranteed` for the new one |

  - This one with `NLS_LANG = "JAPANESE_JAPAN.AL32UTF8"` and `--unspecified UPL004=measured` displays the lines below. Without the option it ends at the last block. Before it was `GREET     0`, `WRONG -6550`, `31-DEC-99`:

    ```cobol
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2) IS
                 BEGIN NULL; END; END-EXEC
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2,
                 B VARCHAR2) IS BEGIN NULL; END; END-EXEC
               EXEC SQL EXECUTE BEGIN GREET('Ann'); END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "GREET" SHOWN
               EXEC SQL CREATE PROCEDURE WRONG IS
                 BEGIN NOWHERE; END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "WRONG" SHOWN " " SQLWARN5
               EXEC SQL EXECUTE
                 BEGIN :TODAY := DATE '1999-12-31'; END;
               END-EXEC
               DISPLAY TODAY
    ```

    ```
    GREET -6550
    WRONG     0 W
    99-12-31
    ```

  - Test: `the_example_of_units_and_formats_by_the_interpreter` (`apps/cobaltite-cli/tests/guide_sqlerrd.rs`).
- An overloaded name whose parameters differ in PLS_INTEGER and NUMBER, called with NVL, GREATEST or the like of NULL (`P(NVL(NULL, 5))`), is refused:
  `a call of the overloaded P with an argument whose type is not known before it runs, such as a CASE with results of different types, or a function whose numeric type was not measured`. Put the value into a variable of the type wanted, and give that.
- A subprogram with a parameter `OUT CHAR` or `IN OUT CHAR` (or NCHAR), whose argument is not a CHAR, is refused before the block runs, also a stored one and by CALL:
  `not supported yet in PL/SQL: an OUT or IN OUT parameter of CHAR or NCHAR whose argument is of another type, as no manual tells its length` (`UPL001`).
  - `--unspecified UPL001=measured` takes the length of the argument, as Oracle Database Free does, with a warning ([unspecified behaviour](../../unspecified-behaviour.md#points-of-the-plsql-interpreter)). It serves a variable of the block. A host variable is bound with at least 8191 characters, so that the padded value is longer than it and is [cut](sql.md#texts-which-a-block-gives), also with `plsql = "database"`. With an indicator variable it is refused after the block, as the indicator would get the length of that bind: leave out the indicator, or give the host variable a CHAR variable of the length wanted. An argument which is no text is refused also then.
  - Hit: a variable of VARCHAR2, and a host variable which is no CHAR: `PIC X` with `PICX=VARCHAR2`, and VARCHAR.
  - Not hit: `PIC X` with `PICX=CHARF`, the default, a CHAR variable, and parameters `IN CHAR`.
  - With `PIC X(5)` for NAME, this block is refused with `PICX=VARCHAR2`:

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(:NAME);
    END;
  END-EXEC
  ```

  - What to do: give it a CHAR variable of the length wanted. This block runs with each PICX:

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      C CHAR(5);
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(C);
      :NAME := C;
    END;
  END-EXEC
  ```

  - Or change the parameter to VARCHAR2, or compile with `PICX=CHARF`.
  - Searched: [evidence.md](../../evidence/plsql.md#plsql-char-parameters). Test: `a_char_out_parameter_of_another_type_in_the_guide` (cobaltite-interp).
- DBMS_LOB works on the internal LOBs of a block, without the database or answers: CLOB, BLOB and NCLOB variables, temporary LOBs (CREATETEMPORARY and FREETEMPORARY), assignment of text to CLOB or NCLOB, and OPEN, CLOSE, ISOPEN, GETLENGTH, READ, WRITE, WRITEAPPEND, APPEND, ERASE, TRIM, SUBSTR, INSTR, COPY and COMPARE ([evidence.md](../../evidence/plsql.md#plsql-dbms-lob)). A locator of a LOB as a bind variable of a block is refused, as the LOB is of the description or of the database.
- `||`, LENGTH, INSTR and the character functions of SQL take a CLOB or an NCLOB, and a comparison, IN, BETWEEN, LIKE and the selector of a CASE compare a CLOB as a nonpadded text. UPPER, LOWER, NLS_UPPER, NLS_LOWER, SUBSTR, REPLACE, TRIM, LTRIM, RTRIM, LPAD, RPAD, CONCAT, REGEXP_SUBSTR and REGEXP_REPLACE give a CLOB (an NCLOB for an NCLOB); TO_CHAR, INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, COMPOSE, DECOMPOSE and NLSSORT, SUBSTRC, SUBSTR2 and SUBSTR4 convert a CLOB to a VARCHAR2, ORA-06502 when it is longer than 32767 bytes. `||` gives one, also longer than 32767 bytes. EXECUTE IMMEDIATE and OPEN FOR take a CLOB, and EMPTY_CLOB(), TO_CLOB, TO_NCLOB and TO_BLOB give a LOB ([evidence.md](../../evidence/plsql.md#plsql-dbms-lob)).
  - A result without characters is an empty CLOB, which is not NULL, as in Oracle: `REPLACE(C, 'banana', '') IS NULL` is FALSE.
  - A comparison of a CLOB with a value which is neither a text, a RAW nor a ROWID is PLS-00306 as in Oracle. In IN, BETWEEN and CASE a CLOB fits only a text, a CLOB or an NCLOB: another type, also a RAW or a ROWID, is PLS-00383 in IN, PLS-00392 in BETWEEN and PLS-00615 in CASE. LIKE takes numbers, dates, RAW and ROWID as their text.
  - LENGTHB, INSTRB and SUBSTRB of a CLOB are ORA-22998 in AL32UTF8 and JA16SJIS.
  - What was not measured ends the block with `not supported yet in PL/SQL: …`: IN, BETWEEN or CASE of a CLOB or a BOOLEAN with a record or a collection, and LIKE of one; SUBSTR which cuts a character beyond U+FFFF or starts before the first character; LPAD or RPAD of an empty CLOB, to less than 1 or to more than 1000000 characters; GREATEST or LEAST with a date; a REGEXP function other than REGEXP_COUNT of a freed CLOB; and LENGTHB, INSTRB or SUBSTRB in another database character set ([evidence.md](../../evidence/plsql.md#plsql-dbms-lob)). Use a VARCHAR2 for those: `V := C; IF V = 'abc' THEN …`.
  - Oracle converts a number or a text beside a BOOLEAN which is the first value of IN or BETWEEN or the selector of a CASE (`TRUE IN (1)` is TRUE). This is not done yet and ends the block with `not supported yet in PL/SQL: …`. Compare the BOOLEAN with TRUE or FALSE.
- A CLOB does not convert to a number: with `N` a NUMBER, `N := C || '1'` is PLS-00382, and `(C || '1') + 1` or `ABS(C || '1')` PLS-00306, as in Oracle, also where `C` is NULL. Use a VARCHAR2: `V := C || '1'; N := V;`. A BLOB beside `||` is PLS-00306.
- Time zones: TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE variables and literals with an offset, SESSIONTIMEZONE, DBTIMEZONE, SYSDATE, CURRENT_DATE, CURRENT_TIMESTAMP, LOCALTIMESTAMP, SYSTIMESTAMP, FROM_TZ, SYS_EXTRACT_UTC, TZ_OFFSET, AT TIME ZONE and AT LOCAL, and EXTRACT of TIMEZONE_HOUR, TIMEZONE_MINUTE, TIMEZONE_REGION and TIMEZONE_ABBR ([evidence.md](../../evidence/plsql.md#plsql-time-zones)). A block reads the session's and the database's time zones from the database when its text, or that of a stored subprogram, has a word of time zones; without a database they are `+00:00`. SYSDATE and SYSTIMESTAMP are the time of the database server, so that a program gives the same with `plsql = "interpreter"` as with `"database"`; without a database they are the clock of this machine at `+00:00`. A time zone region (Europe/Paris, US/Eastern) is refused where its offset is needed, as it needs the time zone file of the database.
- What it does not do yet, and what the manual does not tell, is refused with `not supported yet`; nothing
  is guessed ([evidence.md](../../evidence/plsql.md#plsql-number-arithmetic)).
- A message of an error is that of the release of `kind`: those of 19 and 21 without the `Help:` line, and
  those of 23 and 26 with it ([evidence.md](../../evidence/plsql.md#plsql-versions)).
- Tests: `blocks_of_pl_sql_by_the_interpreter` (crates/cobaltite-interp/tests/sql), and
  apps/cobaltite-cli/tests/oracle/plsql, with answers and the interpreter, and with the database.

Static SQL in a block (SELECT INTO also with a WITH clause, INSERT, UPDATE, DELETE, MERGE, COMMIT,
ROLLBACK, SAVEPOINT, LOCK TABLE, SET TRANSACTION) goes, with `connect`, to the database. Without it,
it goes to the answers of the description of the input; a statement without an answer is refused.

- With a database, the database parses each statement when the block is compiled, as Oracle does: a
  name of PL/SQL in it which is no column becomes a bind variable (LR 23, Appendix B); errors of the
  compilation of SQL, such as ORA-00904, ORA-00942 and ORA-00932 and the syntax errors ORA-00936,
  ORA-00907, ORA-00923, ORA-03047 and ORA-03049, are given with Oracle's line, column and message;
  ORA-00979 and ORA-00937 are raised at execution, as Oracle raises them. Other errors of the
  compilation, which no page explains, are refused
  ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- With answers, an answer is found by the text of the statement as the block has it, with the names
  of the host variables, and by `with`. A query gets `rows`; INSERT, UPDATE, DELETE and MERGE need
  `row-count`; INSERT, UPDATE and DELETE with RETURNING INTO get `rows`, the values which it
  returns, and `row-count`; an error is `sqlcode` with `message`, which SQLERRM gives. A variable of
  PL/SQL in the statement is a bind variable of it, by its name in `with` (a table column of the
  same name is in the text of the answer):

  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- An answer with `columns` (as for `DESCRIBE OUTPUT`, below) also tells the columns of a query of SQL without a database: a `%ROWTYPE` of a table (`SELECT * FROM T`), of an explicit cursor and the implicit record of a cursor FOR loop take their fields from it. Without such an answer a `%ROWTYPE` is refused with the reason.

- SELECT INTO raises NO_DATA_FOUND without a row and TOO_MANY_ROWS with more than one; SQL%ROWCOUNT, SQL%FOUND, SQL%NOTFOUND and SQL%ISOPEN are as
  Oracle gives them. Columns and targets of different counts are ORA-00947 or ORA-00913 at the
  token after the targets (FROM, WHERE or the semicolon).
- After a SELECT INTO without a row, NO_DATA_FOUND, its variables have the values which they had: Example 12-3 (LR 23, 12-8) displays such a
  value in the handler, and shows the result. A host variable and the INTO of EXECUTE IMMEDIATE
  keep their value too, as measured on Oracle Database Free 23.26.4. Only a SELECT INTO without a row leaves them so.
- A variable of INTO has no defined value after a SELECT or FETCH which raised another exception, as TOO_MANY_ROWS or ORA-06502, or the
  NO_DATA_FOUND of a subscript (an element which an associative array does not have), nor after
  an INSERT, UPDATE, DELETE or MERGE with RETURNING INTO of no row (LR 23, 7-2). This is the point `UPL002`:
  - The block ends where it reads such a variable. One which gets a value first, or is not read, is no matter,
    and an OUT parameter hands it on.
  - A host variable which the block leaves so is not known: `run` and a compiled program end
    where the program looks at it.
  - `--unspecified UPL002=measured` takes what Oracle Database Free 23.26.4 leaves, with a warning: with more than
    one row the first one, but in a host variable the value before; after RETURNING INTO of no row the value before.
  - Who is affected: a program whose handler leaves the host variable as it is, and which looks at it then. This one ends
    at the second `DISPLAY`, with the message below. A version without this check goes on with a value which the
    guide does not promise:

    ```cobol
               EXEC SQL EXECUTE
                 BEGIN
                   SELECT NAME INTO :CUST-NAME FROM CUST WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN TOO_MANY_ROWS THEN :HOW-MANY := 2;
                 END;
               END-EXEC
               DISPLAY "FOUND " HOW-MANY
               DISPLAY CUST-NAME
    ```

    ```
    CUST-NAME is used, but what is in it is not known, as it comes from what the block of PL/SQL left in :CUST-NAME, as a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    Look at the variable only where the block found one row, or give it a value in the handler, as
    `:CUST-NAME := ' ';`. Without a change of the program, `measured` goes on as Oracle Database Free does.
  - Also affected: a handler of NO_DATA_FOUND which reads the target of a `SELECT INTO`, `FETCH` or `EXECUTE IMMEDIATE ... INTO`
    whose subscript raised it. There is a row here, but no `PLACES(9)`. The block ends in the handler; a version without this
    check goes on and displays `none`:

    ```cobol
               EXEC SQL EXECUTE
                 DECLARE
                   TYPE T_PLACES IS TABLE OF PLS_INTEGER
                     INDEX BY PLS_INTEGER;
                   TYPE T_NAMES IS TABLE OF VARCHAR2(5)
                     INDEX BY PLS_INTEGER;
                   PLACES T_PLACES;
                   NAMES T_NAMES;
                 BEGIN
                   NAMES(1) := 'none';
                   SELECT NAME INTO NAMES(PLACES(9)) FROM CUST
                     WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN NO_DATA_FOUND THEN :CUST-NAME := NAMES(1);
                 END;
               END-EXEC
               DISPLAY CUST-NAME
    ```

    ```
    the block reads NAMES, but a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    Test the subscript before the statement (`IF PLACES.EXISTS(9) THEN`), or give the value in the handler without reading the
    target (`:CUST-NAME := 'none';`). `measured` displays `none`.
  - Tests: `single_handler_for_multiple_exceptions_12_8`, `variables_of_into_undefined_7_2` (`crates/cobaltite-plsql/tests/sessions.rs`),
    `variables_of_into_undefined_7_2_upl002` (`crates/cobaltite-interp/tests/sql/cases.rs`),
    `host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002` (`apps/cobaltite-cli/tests/compile.rs`),
    `the_example_of_a_variable_of_into_7_2` (`apps/cobaltite-cli/tests/guide_sqlerrd.rs`).
- SELECT INTO with a WITH clause is a query, and a variable of PL/SQL in the WITH clause is a bind
  variable as elsewhere. LOCK TABLE and SET TRANSACTION change no rows: SQL%ROWCOUNT is 0 and
  SQL%FOUND FALSE, and with answers neither needs `row-count`. The database parses both when the
  block is compiled, and raises ORA-01453 for a SET TRANSACTION which is not first in its transaction
  ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- BULK COLLECT INTO a collection (LR 23, ch. 13, "BULK COLLECT Clause"): the query gives all its
  rows, which replace the elements of each collection (an associative array loses the indexes it
  had; a null nested table or varray is initialized). With no row no exception is raised: the
  collection is empty and not found. SQL%ROWCOUNT is the number of rows. The columns are converted
  to the element type as an assignment converts them (a number into a VARCHAR2, a text which is a
  number into a NUMBER). A host table `:T` whole is the target as any collection. An associative
  array indexed by VARCHAR2 is PLS-00657 at the target, with ORA-03056 and Statement ignored; a
  target which is no collection is PLS-00497, with ORA-03056 ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- RETURNING ... INTO of INSERT, UPDATE and DELETE (LR 23, ch. 14, "RETURNING INTO Clause"): the
  values go into variables, a record, or host variables, converted as an assignment converts them.
  With no row SQL%ROWCOUNT is 0 and the targets are undefined (`UPL002`, above). More than one row is
  TOO_MANY_ROWS (ORA-01422 with "DML Returning: Too many rows"): the first row goes into the
  targets, the statement's changes are undone as a failing statement of PL/SQL is, and SQL%ROWCOUNT
  is 2 for UPDATE and DELETE (also of three rows), 0 for MERGE (dynamic MERGE; a static MERGE with
  RETURNING INTO is refused).
  The database gets `RETURNING expr INTO :placeholders` and gives the values back. An undeclared
  target is PLS-00201 and a constant PLS-00403, each with ORA-03057 at the target; too few or too
  many targets for the expressions of RETURNING is ORA-00947 or ORA-00913 at the semicolon after the
  statement, and the same for the fields of a record. A record among more than one target (also a
  collection of records in BULK COLLECT INTO) is PLS-00494 at the DML statement with ORA-03057 at
  the first target, before the count of the values; a wrong target before the record gives only its
  own errors. Targets of types other than numbers, texts and dates are refused
  ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- RETURNING ... BULK COLLECT INTO collections (LR 23, ch. 13, "BULK COLLECT Clause"; ch. 14,
  "RETURNING INTO Clause"), in static DML, in FORALL and in `EXECUTE IMMEDIATE ... RETURNING BULK
  COLLECT INTO`. The rules:
  - Each collection gets the values of every row, converted to its element type, and is replaced
    whole. More than one row is no error. With no row the collection is empty and SQL%ROWCOUNT is 0.
  - In FORALL the rows of all the iterations go in together. When an iteration fails, the rows of
    the iterations before it still go in.
  - Element types: numbers, texts, DATE, RAW and BOOLEAN.
  - More rows than a varray's LIMIT is ORA-22165. The varray keeps the elements which fit, and the
    statement (in FORALL, that iteration) is undone, while SQL%ROWCOUNT still counts its rows.
  - At compile time: a scalar or record target is PLS-00497; an associative array indexed by
    VARCHAR2 is PLS-00657; an undeclared target is PLS-00201; a constant is PLS-00308 with
    PLS-00403. In static DML each comes with ORA-03057.
  - Too few or too many targets is ORA-00947 or ORA-00913 at the semicolon.
  - Details: [evidence.md](../../evidence/plsql.md#plsql-static-sql).
- FORALL (LR 23, ch. 13, "FORALL Statement"): INSERT, UPDATE, DELETE or MERGE runs for each
  index; the iteration variable may appear in the DML statement only as the subscript of a
  collection, `a(i)`, or a field of its record element, `a(i).f`, which is bound as an array
  (elsewhere it is PLS-00430 at it and PLS-00435 at the statement; none is PLS-00435 alone). The
  bounds are `low .. high`, `INDICES OF` a collection [BETWEEN], or `VALUES OF` a collection of
  PLS_INTEGER. SQL%ROWCOUNT is the rows of all the
  iterations; an error stops it, keeping the rows of the iterations before and not running those
  after. SQL%BULK_ROWCOUNT(i) gives the rows of the iteration with index i of the last FORALL
  (ORA-06532 outside its bounds, ORA-06531 before any FORALL).
  - `SAVE EXCEPTIONS` saves the error of each iteration and goes on; if there was one, after the
    iterations ORA-24381 "error(s) in array DML" is raised. SQL%BULK_EXCEPTIONS.COUNT is their
    number; SQL%BULK_EXCEPTIONS(i).ERROR_INDEX is the iteration counted from 1, also for INDICES
    OF, and `.ERROR_CODE` its positive ORA code. A NULL index is ORA-06502, an index outside 1 to
    COUNT ORA-06532, and before any FORALL both are ORA-06531.
  - A range whose lower bound is above its upper bound does nothing at all: SQL%ROWCOUNT,
    SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS stay as they were. `VALUES OF` an empty collection
    runs no iteration: SQL%ROWCOUNT is 0, SQL%FOUND FALSE, and SQL%BULK_ROWCOUNT and
    SQL%BULK_EXCEPTIONS are empty.
  - INDICES OF and VALUES OF (LR 23, ch. 14, "FORALL Statement", 14-106 and 14-107): each error
    is followed by `PL/SQL: Statement ignored` at the keyword INDICES or VALUES, and the DML
    statement is not checked. A name which is not declared is PLS-00201 at it; a variable which
    is no collection, or an associative array indexed by VARCHAR2, is PLS-00668 at it. VALUES OF
    also takes no varray of any element: PLS-00707 at VARRAY of its type; and no collection whose
    element is other than PLS_INTEGER, BINARY_INTEGER or one of their subtypes: PLS-00667 at
    TABLE of its type.
  - An element which the collection does not have, of any kind (no key, a deleted element, past
    the end, index 0 of a varray, a collection not initialized), is ORA-22160 "element at index
    [i] does not exist" at its iteration: SQL%ROWCOUNT is the rows of the iterations before it.
    A NULL value of `VALUES OF` is ORA-22160 "element at index [null] does not exist" at its
    iteration in the same way; `SAVE EXCEPTIONS` saves both as any other error.
  - RETURNING INTO scalars or a record in FORALL: the first iteration may give back one row, the
    later ones none. A later iteration with a row (also when the first had none) is TOO_MANY_ROWS:
    its changes are undone and the targets keep what the first iteration gave. SQL%ROWCOUNT then
    adds 1 for UPDATE and DELETE and 0 for INSERT and MERGE. With SAVE EXCEPTIONS each such
    iteration is saved with code 1422.
  - After an error which stops a FORALL, SQL%BULK_ROWCOUNT is 0 for that iteration and the ones
    after it ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- WHERE CURRENT OF in UPDATE and DELETE (LR 23, ch. 14, "UPDATE Statement Extensions", "DELETE
  Statement Extension"; ch. 7, 7-53, "SELECT FOR UPDATE and FOR UPDATE Cursors"): the cursor must
  be an explicit cursor declared with FOR UPDATE, and the statement changes the row which its last
  FETCH got, also again without another FETCH and after COMMIT or ROLLBACK. Before a FETCH, or
  after one which got no row, that is ORA-01410; of a cursor which is not open or which was closed,
  ORA-01001. A cursor without FOR UPDATE is PLS-00404, an undeclared one PLS-00201 and a cursor
  variable PLS-00413, each at its name with ORA-03058 and SQL Statement ignored. With a database
  the cursor query selects ROWID as an extra column and the statement has `ROWID = :placeholder`;
  with answers the cursor query gives its columns and the answer of UPDATE or DELETE has the
  statement as written. Stored subprograms take the same way ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- Static SQL takes variables and columns of DATE, TIMESTAMP, RAW, ROWID and BOOLEAN (LR 23,
  ch. 4): SELECT INTO, BULK COLLECT and RETURNING INTO put them into variables of those types (a
  DATE or TIMESTAMP of the database as it is; RAW as hexadecimal characters, with
  ORA-06502 "raw variable length too long" beyond 2n; ROWID as its characters; BOOLEAN), and
  variables of RAW, DATE and BOOLEAN are bound as those types in the SQL. With answers the values
  are texts which fit the same way, and stored subprograms go the same way
  ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- A text bind variable of a block takes 8191 characters (32764 bytes): LENGTH(:1) of them is
  8191, SELECT INTO a column or ROWID writes into it, WHERE ROWID = :1 is ORA-01410, WHERE
  DUMMY = :1 is ORA-01722, and a date text padded with spaces to 8191 characters into a DATE
  variable equals that date ([evidence.md](../../evidence/plsql.md#plsql-static-sql)).
- NCHAR and NVARCHAR2 variables (national character set AL16UTF16, sizes in characters) and, in
  expressions, SOUNDEX, COMPOSE, DECOMPOSE, NCHR and CAST (SQL Language Reference 23, ch. 7,
  Table 7-1 on p. 61). A CAST is `CAST(expr AS type)` with no length, precision or scale in
  PL/SQL. A number to INTEGER, SMALLINT, DECIMAL or NUMERIC is rounded to a whole number. As at Oracle
  with the default PLSQL_OPTIMIZE_LEVEL, 2 (at 0 and 1 Oracle rounds), a text is not where the CAST alone, or beside a literal which changes
  nothing, as `+ 0`, goes straight into a numeric host variable, or is the value of a function or an argument of a
  constructor: `:HV := CAST('12.5' AS INTEGER)` gives 12.5. For 13, with `N NUMBER` in the block, write
  `N := CAST('12.5' AS INTEGER); :HV := N;`. In a loop, in a block with GOTO, or beside another such CAST
  which can be of the same text, the block ends instead (`…: Oracle computes it once …`), as Oracle gives 12.5 for the first and 13 for the others. Where Oracle rounds in some cases only (into a parameter or a variable of an outer
  subprogram; for OTHERS; with `+`, `-`, `*` or `/` and an operand which is no literal; in NVL, NVL2 or TO_NUMBER) the block ends: `not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC with digits after the point, or more than 38 before it, which goes straight into a NUMBER …: Oracle does not always round it there. Put it into a variable of the block first`. So does `RETURN NVL(N, CAST(T AS INTEGER))` where N is not NULL and T is too long or no number, or is a function of the program, also into a parameter or a variable of an outer subprogram, or with the NVL in NVL2 or TO_NUMBER, or in a constructor beside an operator or in NVL: `not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC in the second argument of NVL whose first is not NULL … with some settings Oracle converts it although it is not needed. Put it into a variable of the block first`. The
  conversions it takes, the character sets of its results and the errors are in
  [evidence.md](../../evidence/plsql.md#plsql-national-functions).
- NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT (BINARY and BINARY_CI), NLS_CHARSET_NAME,
  NLS_CHARSET_ID, NLS_CHARSET_DECL_LEN and EXTRACT of datetimes and intervals (SQL Language
  Reference 23, ch. 7); an NLS_SORT which Oracle does not have is ORA-06502, and a linguistic
  sort of NLSSORT is refused ([evidence.md](../../evidence/plsql.md#plsql-nls-functions)).
- Characters other than ASCII in the functions: UPPER, LOWER and INITCAP use the case tables of
  Oracle (by code point, for AL32UTF8 and AL16UTF16; the database character set keeps a case which
  would make the character longer), ASCII gives the bytes or the UTF-16 units, CHR above 127 the
  bytes of the number in AL32UTF8 (ORA-29275 when they end in the middle of a character),
  SUBSTRB which cuts a character spaces its bytes (and in NCHAR or NVARCHAR2 takes whole UTF-16
  units), NEXT_DAY reads the day in LOWER's case, and a format of ROUND or TRUNC of a date with a
  character other than ASCII is ORA-01821 ([evidence.md](../../evidence/plsql.md#plsql-other-characters)).
- LPAD and RPAD of characters other than ASCII are refused in every character set, NCHAR and
  NVARCHAR2 included, where such a character would be counted: in the text, or in the pad when it
  is used; the message says which. n is the length of the result as displayed on a terminal, which differs from
  the number of characters in some multibyte character sets (SQL Language Reference 19c, 23ai and
  26ai, ch. 7, LPAD and RPAD), and no manual gives the display length of a character.
  - ASCII characters, control characters too, count one column each, as Oracle Database Free
    23.26.4 gives in AL32UTF8 and JA16SJIS.
  - Oracle gives 2 columns for 日 and ア in both sets, 1 or 2 for Α and Ж by the set, and a blank
    for a cut wide character (`RPAD('日本', 3, '*')` is `日 `); the table is in
    [evidence.md](../../evidence/plsql.md#plsql-other-characters).
- The database character set: PL/SQL has the values of CHAR and VARCHAR2 in it (PL/SQL
  Language Reference 23, 3-1), so the interpreter counts their bytes in that of the database of
  `connect`, or without `connect` in AL32UTF8. It does in AL32UTF8, UTF8, US7ASCII, JA16SJIS,
  JA16EUC and their TILDE forms, with the mappings of the Japanese sets which Oracle Database Free
  has; a database in another set is refused before a block.
  - Counted in that set: the size of `CHAR(n)` and `VARCHAR2(n)` and the blanks of a CHAR; the
    32,767 bytes which any of them has at most, also `CHAR(n CHAR)` and `VARCHAR2(n CHAR)`, whose
    size is in characters and a CHAR padded to n characters (4-22 to 4-24, "Declaring Variables
    for Multibyte Characters", which names JA16SJIS); LENGTHB, SUBSTRB of whole characters,
    ASCII, NLSSORT, UTL_RAW.CAST_TO_RAW; the order of comparisons and of the keys of associative
    arrays, and the size of those keys; the buffer of DBMS_OUTPUT; NLS_CHARSET_ID('CHAR_CS').
  - Refused in a set other than AL32UTF8, as they were measured in AL32UTF8 only: INSTRB,
    COMPOSE, DECOMPOSE, INITCAP and NLS_INITCAP of characters other than ASCII; UPPER,
    LOWER, NLS_UPPER, NLS_LOWER, and NLSSORT with BINARY_CI, of a character which has another
    case; CHR above 127; SUBSTRB which cuts a character; UTL_RAW.CAST_TO_VARCHAR2 of bytes other
    than ASCII; DBMS_LOB.READ of characters other than ASCII into a text.
  - A character which the set does not have as itself (é and ¥ of JA16SJIS, which Oracle has as
    other characters there) is refused: in the block and in the values given to it before it
    runs, and where its bytes count.
  - A `CHAR(n CHAR)` which its blanks would make longer than 32,767 bytes is refused, as no manual
    tells what Oracle does then.
  - A text bind variable has the bytes which the database path gives PL/SQL, which the OCI guide
    leaves open (OCI Programmer's Guide 19c, GUID-2A4C92CD), as measured on Oracle Database Free at a
    database in AL32UTF8 and one in JA16SJIS with NLS_LANG in each set: the client binds 8191
    characters of its set (32764 bytes in AL32UTF8, 16382 in JA16SJIS, 8191 in US7ASCII); with
    NLS_LANG in the database character set PL/SQL has those bytes, else three times them at
    AL32UTF8 and two times at JA16SJIS, at most 32767. A longer value is ORA-06502.
    - A longer value or declared length makes the bind larger, as with a database (below), in a block, a CALL
      and the elements of a host table.
    - A `PIC X(32767)` with PICX=VARCHAR2 gets all its 32767 bytes, also with `plsql = "database"` and in the elements of
      a host table: the bind counts bytes (Developer's Guide 26, 4.1.2.20). A program whose block gives 32765 bytes or more in AL32UTF8, or 32767 in
      JA16SJIS, UTF8 or JA16EUC, gets the value and SQLCODE 0, where it was ORA-06502 (SQLCODE -6502). Nothing is to do, unless the program tests for that error.
    - A block which `EXECUTE IMMEDIATE` runs has for a text of `USING OUT` or `IN OUT` the length of that
      variable, for a parameter that of its argument, and for a CHAR or NCHAR which is only OUT 2000 bytes or 1000
      characters, as measured on Oracle Database Free 23.26.4.
    - A value which goes with more than 32767 bytes is a LONG for Oracle, which the interpreter does not have.
      A block or CALL with such a host variable is refused before it runs, with `not supported yet in PL/SQL: the
      value of the text bind variable 1 of a block of PL/SQL or CALL has 40000 bytes`. It concerns a text or a
      RAW from 32768 bytes. Let the database run the blocks of such a program:

      ```toml
      [database]
      kind = "oracle:23"
      connect = "//localhost:1521/FREEPDB1"
      plsql = "database"
      ```

    - Three more are refused before the block runs, also when it only reads the value:
      - An element of a host table which is longer than the largest bind, such as one of 40000 bytes. `plsql = "database"`
        refuses it too: give the table shorter elements, or pass the text in a host variable which is no table.
      - A CHARF host variable of more than 32767 bytes. `plsql = "database"` runs it.
      - A text of at most 32767 bytes in NLS_LANG which has more in the character set of the database, such as 10923
        half-width katakana of JA16SJIS, 32769 bytes of AL32UTF8. With `plsql = "database"` it is ORA-01460.

    - Where NLS_LANG is not the database character set, Oracle cuts a value longer than the bind of
      the client without an error; the interpreter cuts it so, and the point `USQ056` refuses it after the
      block by default ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
    - At a database in another set, a block which may give a text bind variable or an element of a host table a value is refused
      before it runs.
    - With a database (`plsql = "database"`, and SQL statements), a text bind is sized to its value,
      as the OCI guide leaves the size to the program. So a host value longer than 8191
      characters goes to the database, and only Oracle's own limits are left:
      - 8191 characters of NLS_LANG where its bytes fit them: the bind above, whose sizes and cuts
        were measured.
      - Else, in a block or CALL, 32767 bytes, which it takes as a VARCHAR2. In a statement of SQL the most characters within
        32767 bytes (32767 in US7ASCII, 16383 in JA16SJIS, 10922 in UTF8).
      - Else as many characters as its bytes need, which the database takes as a LONG: a block takes
        it, SQL refuses it with ORA-01461 except into a LONG or CLOB column.
      - A PIC N value the same way, in UTF-8: 8191 characters of up to 4 bytes, else a LONG.
      - This holds for blocks, SQL statements, OPEN, RETURNING and host tables in INSERT, UPDATE or
        DELETE, whose rows get the size of their longest value. ODPI-C's DPI-1019 is not reached.
      - The elements of a host table of VARCHAR2 in a block (6-10 to 6-13) are sized to the longest of
        them and to their declared length (`an_element_of_a_host_table_sized_to_it_t0569`):
        - 8000 characters of NLS_LANG where they fit (2000 for a table which goes as CHAR, such as
          EXEC SQL VAR CHARZ), else 32767 bytes, the most of a VARCHAR2 of PL/SQL
          (PL/SQL Language Reference 19, "VARCHAR2 Data Type").
        - An element of more than 32767 bytes, a CHARF too, is refused before the block, in run and in Java:
          ODPI-C has no dynamic buffer for a table.
        - Java refuses an element of exactly 32767 bytes too, as not supported yet, as its JDBC driver takes and gives
          at most 32766: before the block for one which goes in, and after it for one which the block gives, whose
          changes since its last COMMIT are then undone. Not so with NLS_LANG and the database in JA16SJIS, where the elements go as hexadecimal characters.
      - Java does the same, except where JDBC cannot send a value as run does: a text of more than
        32767 bytes in a block or CALL (Java has it in a local VARCHAR2 of the block) and a PIC N of
        more than 32764 bytes of UTF-8 (JDBC sends an NCLOB) are refused as not supported in Java
        yet, before anything is sent, at the default level and with `unguaranteed`.
      - The result of run does not depend on whether Oracle shares the cursor of a statement text run
        before with other bind lengths. Measured on Oracle Database Free 23.26.4 with
        dynamic SQL prepared once and executed with lengths up, down and on a fresh text each time,
        in CHAR (PICX=CHARF), VARCHAR2 (PICX=VARCHAR2), PIC N and a VARCHAR in static SQL, with
        NLS_LANG in US7ASCII, AL32UTF8 and JA16SJIS, around 2000, 4000, 8191, 16383 and 32767 bytes.
        So do, with NLS_LANG in US7ASCII, static blocks (8191 to 32767 bytes) and INSERT (9000 to
        40000 bytes; also into a CLOB, of a host table and with RETURNING). Java gives the same as run.
      - Java refuses a PIC N of more than 16383 characters (more than 32767 bytes of AL16UTF16) as not
        supported in Java yet, before the statement is sent, at the default level and with `unguaranteed`.
        run sends it as an NVARCHAR2, which Oracle refuses (ORA-01460, ORA-01461). The JDBC driver
        sends it as a LONG: an INSERT into a LONG column gave a row on a fresh cursor and ORA-01401 on
        one shared with a shorter value.
      - Java gives a CHARF of more bytes than the standard bind of a block the bytes PL/SQL has for
        it, at most 32767, as run binds it as a CHAR of its bytes.
      - Java also refuses as not supported in Java yet, before the statement is sent:
        - a CHARF of more than 32767 bytes in a block or CALL. run sends it as a LONG: PL/SQL gives its
          LENGTH, and ORA-22998 for its LENGTHB;
        - a text which run binds in at most 32767 bytes, but which has more in the database character
          set, such as 10923 half-width Katakana of JA16SJIS at AL32UTF8. Oracle refuses it in run
          (ORA-01460, ORA-01461), but takes it from the JDBC driver into a LONG or CLOB column.
      - At a database in JA16SJIS the JDBC driver needs orai18n.jar for a text of more than 16383
        characters in a block, and fails with ORA-17056 without it. With it Java gives the same as run.
      - In a block or CALL a `PIC X` with PICX=VARCHAR2 is bound by its declared length where that is
        longer than its value, at most 32767 bytes: Oracle gives an output host variable up to its declared length (Programmer's
        Guide 10.2, VARCHAR2 on 4-7 and 4-8), while its trailing blanks do not go in (4-23).
        - So is a `PIC X` which EXEC SQL VAR makes a text without a length field (VARCHAR2, STRING),
          whatever PICX is.
        - A VARCHAR is bound by the length in its length field, which the program must set to the
          declared length before the block (6-1, 6-2, 6-8).
        - CALL ... INTO gives its host variable, a VARCHAR too, at most
          4000 bytes: a function which returns more is ORA-06502, whatever the size of the bind
          (measured on Oracle Database Free 23.26.4, MAX_STRING_SIZE=STANDARD). It is not measured with
          MAX_STRING_SIZE=EXTENDED.
      - What happens now to a VARCHAR whose length field is not the declared length:
        - Shorter, and the block or CALL, INTO included, gives a value longer than the length field:
          the point USQ096, refused by default; with `unguaranteed` the whole value
          ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
        - Shorter, and the value is also longer than the bind above (at least 8191 characters):
          first the point USQ056 where NLS_LANG is another set than that of the database
          (`a_text_bind_cut_usq056_with_the_database_t0506`), ORA-06502 where it is the same
          (`a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534`).
        - Negative, or more than the declared length: refused before the block or CALL, and nothing is
          executed. It is no point of the policy (`a_length_field_out_of_range_before_a_block_t0571`,
          tests/oracle.rs; `a_length_field_out_of_range_before_a_block_6_1`, cobaltite-interp and Java).
      - Also in a block or CALL:
        - A PIC N is still bound by its value, and the interpreter of PL/SQL still has the 8191 characters.
        - Tests: `a_text_bind_of_a_block_has_the_declared_length_t0571` (tests/oracle.rs, run and Java)
          and `a_text_bind_of_a_block_has_the_declared_length_4_8` (cobaltite-description).
      - The size of a bind, not its value, decides how long an expression with it can be in SQL
        (measured on Oracle Database Free 23.26.4, MAX_STRING_SIZE=STANDARD). With a bind of more than
        4000 bytes in the database character set, `:1 || x` gives up to 32767 bytes. With a smaller one
        `||` is ORA-01489 above 4000 bytes, and RPAD cuts its result to 4000 without an error.
        - run binds a text or PIC N, NULL too, as one of more than 4000 bytes, and a CHARF as a CHAR of
          its host variable: n bytes, counted as n of the widest characters of NLS_LANG, times 3 at a
          database in AL32UTF8 and 2 at one in JA16SJIS if NLS_LANG is another set.
        - Java binds with the same sizes in a query, INSERT, a host table, RETURNING, and for the items of
          an ANSI descriptor or an SQLDA, NULL too.
        - In a SQL statement inside a PL/SQL block Java has the text in a variable of the block, which PL/SQL
          binds by its value. Where the statement has `||` or a function such as RPAD or REPLACE, Java puts it in
          an NVL with an empty text of a bind of 32764 bytes, so that the statement has the same limit.
        - A dynamic statement in a block gets the size of the bind too, by `USING` of `EXECUTE IMMEDIATE` or `OPEN`.
          There Java binds the host variable itself.
        - A CHARF stays a CHAR in both, so that it is compared blank-padded with a CHAR (SQL Language Reference 23, "Blank-Padded and
          Nonpadded Comparison Semantics"), as NVL would give a VARCHAR2: Java puts it in an NVL only where it is an operand of
          the longer text, not where it is itself compared.
        - Java does the same in SQL outside a block for a CHARF of 1001 to 2000 bytes which are no valid UTF-8,
          with NLS_LANG and database in AL32UTF8, which it sends in a CAST to a CHAR.
        - Not yet in Java, and refused before anything is executed: outside a block, such a CHARF inside another
          function or a CASE of a longer text, or in a form which is not in the list below; in a block, a text in
          `GROUP BY`, or in `ORDER BY` with `DISTINCT`, which is also elsewhere in a statement with a longer text;
          and a text in `USING` of a dynamic statement which may make a longer text, if the block may give it a value.
        - Also refused in Java, before the block: with `PICX=CHARF`, a host variable which run binds as more than 4000 bytes, in a
          statement of SQL of a block which has `||` or a function such as RPAD or UPPER, in a form which is not in the list below. It is
          not known that Java gives what run gives there.
          - Who is affected: a `PIC X` of more than 4000 bytes; with NLS_LANG in another character set than the database, already one of more than
            4000 bytes as run counts them (above), such as 1334 bytes with US7ASCII at a database in AL32UTF8. Shorter ones are not.
          - The message: "not supported in Java yet: the CHARF of the bind variable 1, which run binds as one of more than 4000 bytes, in a
            statement of SQL of a block of PL/SQL which has || or a function such as RPAD or UPPER, here in …", with the form and the way out.
          - Taken: the variable itself, compared or as a value; `||` and CONCAT as a value, also of a query with UNION,
            DISTINCT, GROUP BY or ORDER BY, but not compared; a CASE; and the functions
            `ASCIISTR`, `CONVERT`, `LPAD`, `LTRIM`, `NVL`, `REGEXP_REPLACE`, `REGEXP_SUBSTR`, `REPLACE`, `RPAD`, `RTRIM`, `SUBSTR`, `SUBSTRB`, `TRANSLATE`, `TRIM`, `INITCAP`, `LOWER`, `UPPER`, `COUNT`, `INSTR`, `LENGTH`, `LENGTHB`; and `DUMP` of the variable itself.
          - Refused, among others: `K = :A || 'X'`; a subquery which gives the value on (`FROM (SELECT :A …)`, `USING` of MERGE, LATERAL, APPLY,
            WITH), also where it would be right; every other function, such as COALESCE or MAX; and COLLATE.
          - The way out for a host variable of more than 4000 bytes: give the value to a variable which the block declares, as long as the
            host variable, here a `PIC X(5000)`. Not for a shorter one, as the text made with such a variable has the limit of 4000
            bytes, and RPAD cuts it without a message:

          ```sql
          DECLARE V CHAR(5000) := :A;
          BEGIN
            SELECT COUNT(*) INTO :N FROM T WHERE K || 'X' = V || 'X';
          END;
          ```

          - The way out for a shorter one, and for a longer one too: `cobaltite run`. For a shorter one also NLS_LANG in the character set of the database.
        - Tests: `the_declared_size_of_a_text_bind_t0623` and `a_text_bind_in_sql_of_a_block_t0626`
          (tests/oracle.rs), `a_text_bind_in_sql_of_a_block_in_java_t0626` (cobaltite-java);
          for the comparison `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded`
          and `a_charf_in_sql_of_a_block_in_java_stays_a_char_where_it_is_compared`.
      - Tests: `a_shared_cursor_with_binds_of_other_lengths_t0605` and
        `a_text_in_the_set_of_the_database_t0605` (tests/oracle.rs; the second in one, two and
        three byte characters at databases in AL32UTF8 and JA16SJIS).
      - Test: `a_text_bind_sized_to_its_value_guid_2a4c92cd` (tests/oracle.rs, measured on Oracle
        Database Free 23.26.4 with NLS_LANG in US7ASCII); `a_text_bind_is_sized_to_its_value_guid_2a4c92cd`
        (cobaltite-description) and the Java probe check the sizes.
    - A CALL whose procedure gives more than the bytes which PL/SQL has is refused before its values
      come back, as not supported (DPI-1037 with ORA-01406). The same in run and Java; it is no point
      of the policy (tested at the default level and with `unguaranteed`, test
      `a_text_bind_cut_usq056_with_the_database_t0506`, tests/oracle.rs).
    - Tests: `the_bytes_of_a_text_bind_guid_2a4c92cd` (cobaltite-description),
      `the_size_of_a_text_bind_in_each_character_set_t0455` (Oracle and the interpreter, sql/oracle.rs).
  - Tests: the cases of `cobaltite-plsql/tests/cases-ja16sjis`, by the interpreter
    (`cases_in_ja16sjis`) and by Oracle Database Free in JA16SJIS
    (`cases_of_plsql_in_ja16sjis_by_oracle`); `the_database_character_sets_of_the_interpreter_t0455`
    (cobaltite-description).
- Static SQL takes columns and variables of INTERVAL YEAR TO MONTH and DAY TO SECOND, NCHAR and
  NVARCHAR2, UROWID, CLOB and NCLOB, and in a statement a field `r.f` of a record or an element
  `c(i)` of a collection ([evidence.md](../../evidence/plsql.md#plsql-static-sql),
  `tests/cases/static_types.toml`):
  - INTERVAL columns go into INTERVAL variables, %ROWTYPE fields and collection elements by
    SELECT INTO, BULK COLLECT and FETCH, and an INTERVAL variable in WHERE is bound as its text;
    an INTERVAL column into a VARCHAR2 is its default format (`+01-02`,
    `+03 04:05:06.700000`). A %ROWTYPE field has the precision of its column, and a value too
    wide for it is ORA-01873.
  - A %ROWTYPE field of an NCHAR or NVARCHAR2 column is NCHAR or NVARCHAR2, with the size in
    characters; such fields are compatible with each other and not with CHAR or VARCHAR2 fields
    (PLS-00382).
  - SELECT INTO a text variable gets a UROWID, CLOB or NCLOB column, converted as Oracle does
    (a UROWID is its rowid characters, a CLOB or NCLOB its text). A text too short for a UROWID,
    CLOB or NCLOB column is ORA-06502 without its detail, unlike one too short for a text or
    ROWID column.
  - A whole record or an associative array in a statement of SQL is PLS-00382 at its name, a
    nested table or varray of the block PLS-00642 at its name, each with no SQL Statement
    ignored; the compilation goes on.
- ROWID is a type of its own: a ROWID and a VARCHAR2 go into each other, a ROWID and a RAW do not
  (PLS-00382 in an assignment). SELECT INTO a record or variable of a column which does not fit
  (a ROWID into a RAW, a RAW or NUMBER into a ROWID, a DATE into a NUMBER) is ORA-00932 at the
  column; a DATE column goes into a TIMESTAMP field at midnight (measured on Oracle Free 23.26.4;
  [evidence.md](../../evidence/plsql.md#plsql-records)).
- Refused still: columns or variables of other types than numbers, texts, DATE, TIMESTAMP, RAW,
  ROWID, BOOLEAN, INTERVAL YEAR TO MONTH, INTERVAL DAY TO SECOND, UROWID, CLOB and NCLOB;
  columns of other types than numbers, texts, DATE, TIMESTAMP, RAW, ROWID, BOOLEAN, NCHAR,
  NVARCHAR2 and INTERVALs into records; a number or a text into a BOOLEAN field; BLOB columns
  (measured: into a RAW they give their bytes, and into a VARCHAR2 their bytes as characters); a
  UROWID variable (measured: it takes only a valid rowid, ORA-01410 otherwise); and errors of the
  compilation other than ORA-00904, ORA-00932, PLS-00382, PLS-00642 and the counts of targets.

Cursors and dynamic SQL are in the interpreter (LR 23, ch. 7 "PL/SQL Cursors", ch. 8 "PL/SQL
Dynamic SQL", ch. 13 "BULK COLLECT Clause", ch. 14 "Explicit Cursor Declaration and Definition",
"OPEN Statement", "OPEN FOR Statement", "FETCH Statement", "CLOSE Statement", "Named Cursor
Attribute", "EXECUTE IMMEDIATE Statement", "Cursor FOR LOOP Statement"):

- Explicit cursors: DECLARE with parameters and defaults, OPEN (positional and named arguments),
  FETCH (also `FETCH c BULK COLLECT INTO collections [LIMIT n]`), CLOSE, `%ISOPEN`, `%FOUND`,
  `%NOTFOUND` and `%ROWCOUNT`, and `FOR r IN c` loops. A cursor FOR loop over a query in
  parentheses, `FOR r IN (SELECT ...)`, or over a cursor, describes its columns for the implicit
  record.
- Cursor variables: weak `REF CURSOR` types, `SYS_REFCURSOR`, and strong `REF CURSOR RETURN
  rowtype`; `OPEN cv FOR` a static query or a dynamic string `[USING ...]`, the same attributes,
  assignment (the cursor is shared) and reopening. For a strong cursor, a static `OPEN FOR` query
  must match the count and assignability of the RETURN record fields (PLS-00382), and a dynamic
  `OPEN FOR` is PLS-00455; a RETURN type which is not a record or not declared is PLS-00362 or
  PLS-00201. A weak cursor variable fits any cursor type, a strong one only its own type
  (PLS-00382 in an assignment, PLS-00306 as a parameter, PLS-00382 in a RETURN). A FOR loop over
  a cursor variable uses the strong cursor's row type, or an explicit iterand type (record or
  scalar); a weak cursor variable without a type is PLS-00859, the cursor variable stays open
  after the loop, and ROWTYPE_MISMATCH (ORA-06504) is not caught by an exception handler
  (measured).
- BULK COLLECT: `FETCH` into collections fills each with the column values and replaces its
  elements, with `LIMIT n` (a number greater than zero; PLS-00438 for an invalid LIMIT, PLS-00439
  without BULK, runtime ORA-06502 for 0 or a negative number and ORA-06500 for a NULL variable);
  `%ROWCOUNT` counts the rows fetched and `%FOUND` is true when LIMIT rows were fetched and false
  when the cursor ended first or LIMIT was absent. A scalar target is PLS-00497 and an
  associative array by VARCHAR2 key is PLS-00657. `EXECUTE IMMEDIATE ... BULK COLLECT INTO`
  works as well; `OPEN FOR` a static query with BULK COLLECT or INTO is refused because Oracle
  rejects it as SQL syntax (ORA-03049).
- BULK COLLECT into a collection of records: `SELECT ... BULK COLLECT INTO`, `FETCH ... BULK
  COLLECT INTO ... [LIMIT n]` and `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` make
  each row one record of the collection, its fields by position.
  - Errors of the compilation: fewer or more columns than fields is ORA-00913 or ORA-00947 (SELECT)
    or PLS-00394 (FETCH of an explicit cursor or strong cursor variable); a collection of records
    with another target is PLS-00494 (SELECT) or PLS-00597 (FETCH, EXECUTE IMMEDIATE); FETCH of
    an explicit cursor whose column types do not fit is PLS-00386.
  - Errors when it runs: a weak cursor variable opened FOR a string, or EXECUTE IMMEDIATE, with
    fewer columns is ORA-01007, with more ORA-00932; more rows than a varray's limit is ORA-22165;
    a value too long is ORA-06502 "Bulk Bind: Truncated Bind", a number beyond its precision
    ORA-06502 "Bulk bind: Error in define".
  - Refused: a field which is a record or a collection, a conversion to or from BOOLEAN, and a
    value which does not convert ([evidence.md](../../evidence/plsql.md#plsql-cursors),
    `tests/cases/bulk_records.toml`).
- Dynamic SQL: `EXECUTE IMMEDIATE` with `INTO`, `USING [IN | OUT | IN OUT]`, `RETURNING INTO`,
  `BULK COLLECT INTO`, and a dynamic PL/SQL block; `OPEN cv FOR` a dynamic string; a `SELECT`
  with no `INTO` never runs. Repeated placeholder names are separate binds in a SQL statement and
  one bind in a PL/SQL block. Missing or extra arguments are ORA-01008 and ORA-01006; an IN bind
  at an OUT position or an OUT bind at an IN position is ORA-06536 or ORA-06537; OUT and IN OUT
  with `INTO` or with `OPEN FOR` a string are PLS-00254. A dynamic DML with `RETURNING INTO` more
  than one row leaves the first row in its target and raises TOO_MANY_ROWS, whose caught SQLERRM
  is that of DML Returning; SQL%ROWCOUNT is 2 for UPDATE and DELETE and 0 for MERGE.
- With a database, cursors use real database cursors through `Sql::open`, `fetch`, `close`,
  `describe` and `execute_returning`; without one, the answers of the description give the rows
  of a query, and a dynamic statement is matched by its text and placeholders.
- Refused still: `OPEN FOR` a static query with `USING`, BULK COLLECT or INTO (Oracle rejects them as ORA-03049), and other cursor expression forms.
- Tests: `crates/cobaltite-plsql/tests/cases/cursors.toml`, checked against Oracle Database Free
  23.26.4, and `cursors_and_dynamic_sql_by_the_interpreter` (crates/cobaltite-interp/tests/sql).

Records and %ROWTYPE (LR 23, ch. 5, "Using %ROWTYPE"; ch. 6, "PL/SQL Collections and Records";
ch. 14, "%ROWTYPE Attribute", "Record Variable Declaration"): a RECORD type and collections are
those of ch. 6; `T%ROWTYPE` of a table or view, `c%ROWTYPE` of an explicit cursor and `v%ROWTYPE` of
a strong REF CURSOR are records whose fields have the names and types of the columns (NUMBER,
VARCHAR2, CHAR, DATE, TIMESTAMP, RAW, ROWID and BOOLEAN; NCHAR and NVARCHAR2, with the size in
characters; INTERVAL YEAR TO MONTH and INTERVAL DAY TO SECOND, with the precision of years or days
and fractional seconds); a weak REF CURSOR or SYS_REFCURSOR has no row type (PLS-00320 at the
variable, which ends the compilation). Without a database the columns of `SELECT * FROM T` and of a
cursor's query come from an answer with `columns` (above); without one, %ROWTYPE is refused with
the reason. Two %ROWTYPE records, and a cursor FOR loop's record, are compatible when their fields
have the same kinds in the same order, also with a RECORD type of the same kinds (NCHAR and
NVARCHAR2 are kinds of their own, compatible with each other and not with CHAR or VARCHAR2); two
TYPE RECORD types are not. SELECT INTO, RETURNING INTO, FETCH INTO and EXECUTE IMMEDIATE INTO put a row into a
record's fields by position, converted as an assignment converts them: fewer columns than fields is
ORA-00913 at the token after the INTO list, more is ORA-00947; a record with another target is
PLS-00494 with ORA-03056 (SELECT INTO) or PLS-00597 (FETCH); an explicit cursor or strong cursor
variable with other columns is PLS-00394. An unknown table is PLS-00201 at its name
([evidence.md](../../evidence/plsql.md#plsql-records), `tests/cases/rowtype.toml`).

Dates in texts, with TO_DATE and TO_TIMESTAMP (SQL Language Reference 19, ch. 2, "String-to-Date Conversion Rules"):

- Without FX, other punctuation goes for that of the format. The text can have more or fewer blanks and punctuation than the format: `TO_DATE('Jan  5 2024', 'Mon DD YYYY')` and `TO_DATE('Jan 5 2024', 'Mon  DD YYYY')` are 5 January 2024.
- Where the text has nothing for the punctuation and the blanks of the format, the number after them needs all its digits. `'Jan05 2024'` fits `Mon DD YYYY`; `'Jan5 2024'` is ORA-01861.
- A block ends with `not supported yet in PL/SQL: …` in the cases below, whose result depends on the current date. The last column has a form which works.

| Ends the block | Message | Write instead |
| --- | --- | --- |
| `TO_DATE('31-01-24', 'DD-MM-YY')` | `YY in TO_DATE, whose century is that of the current year` | `TO_DATE('31-01-24', 'DD-MM-RR')` |
| `TO_DATE('31-01', 'DD-MM')` | `a date without a year in TO_DATE, whose year is that of the current date` | `TO_DATE('31-01-2024', 'DD-MM-YYYY')` |
| `TO_DATE('2024', 'YYYY')` | `a date without a month in TO_DATE, whose month is that of the current date` | `TO_DATE('2024-01', 'YYYY-MM')` |

RAW values in a block (SQL Language Reference 23, HEXTORAW and RAWTOHEX; PTR 23, chapter UTL_RAW):

- HEXTORAW and RAWTOHEX in expressions, and the functions of UTL_RAW (also SYS.UTL_RAW) with their
  constants BIG_ENDIAN, LITTLE_ENDIAN and MACHINE_ENDIAN: the bit, byte, compare, concatenation,
  translation, copy, overlay and range functions, the casts to and from texts, BINARY_INTEGER, NUMBER,
  BINARY_FLOAT and BINARY_DOUBLE, and CONVERT between AL32UTF8, UTF8, WE8ISO8859P1 and US7ASCII.
  Errors inside the package carry the line of SYS.UTL_RAW which Oracle gives
  ([evidence.md](../../evidence/plsql.md#plsql-utl-raw)).
- Refused: bytes which are not valid UTF-8 (CAST_TO_VARCHAR2) or AL16UTF16 (CAST_TO_NVARCHAR2), NaN
  and infinity, and other character sets.
- Tests: crates/cobaltite-plsql/tests/cases/utl_raw.toml, checked against Oracle Database Free 23.26.4.

BINARY_FLOAT and BINARY_DOUBLE in a block (LR 23, ch. 3; SQL Language Reference 23, ch. 2 and 7):

- The types, SIMPLE_FLOAT and SIMPLE_DOUBLE, the literals `1.5f` and `2d`, and the constants such as BINARY_FLOAT_NAN and BINARY_DOUBLE_INFINITY.
- IEEE arithmetic and comparisons with NaN and the infinities, IS [NOT] NAN and IS [NOT] INFINITE.
- Conversions to and from NUMBER, PLS_INTEGER and text in Oracle's text form (`1.5E+000`), TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL, TO_CHAR and TO_NUMBER, and a DATE plus a number of days.
- ABS, CEIL, FLOOR, ROUND, TRUNC, SQRT and SIGN of one value, ROUND and TRUNC to a number of digits (a NUMBER), EXP, LN, LOG, POWER, ATAN2, SIN, COS, TAN, ASIN, ACOS, ATAN, SINH, COSH, TANH, REMAINDER, GREATEST, LEAST and NULLIF.
- The last digit of EXP, LN, LOG, POWER, ATAN2 and the trigonometric and hyperbolic functions does not come from the C library of the system. In a measurement of 42000 values on Linux (x86-64) 11 had another last digit than in Oracle: 8 of EXP, 2 of SIN and 1 of COSH ([evidence](../../evidence/plsql.md#plsql-binary-float)).
- Where Oracle differs from IEEE 754, its values are given: POWER and `**` of 1 or -1 with an infinite exponent is NaN, `POWER(-Inf, Inf)` is -Inf, and a zero of `/`, MOD or unary minus has no sign, so `1 / -0d` is Inf ([evidence](../../evidence/plsql.md#plsql-binary-float)).
- Their variables and columns in static SQL.
- Refused: an infinity or a value of 1.0E+126 or more into a NUMBER (Oracle makes a NUMBER which it shows as `~`), the other SQL functions of these types, a CAST of them to a text or a BOOLEAN, and BULK COLLECT of their columns ([evidence.md](../../evidence/plsql.md#plsql-binary-float)).
- Tests: crates/cobaltite-plsql/tests/cases/binary_float.toml, checked against Oracle Database Free 23.26.4.

The session functions USER, UID, SYS_CONTEXT and SYS_GUID (SQL Language Reference 23, chapter 7)
take their values from the database with `connect`, and from `[database.session]` without it:

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER, and SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID, and SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false is NULL
```

- `user` is a text and `uid` an integer of 32 bits. `userenv` has a text, or `false` for NULL, for each
  parameter of USERENV which the program asks; the name is in upper or lower case, once.
- A name of `userenv` which is not a parameter of USERENV (SQL Language Reference 23, SYS_CONTEXT,
  Table 18, as Oracle Database Free 23.26.4 takes it) is an error when the file is read: that call
  raises ORA-02003.
- Only two values come from others, as the manual says they are the same: SESSION_USER is `user` and
  SESSION_USERID is the digits of `uid` ("the session user (the user who logged on)" of Table 18,
  whom USER and UID name), unless `userenv` gives them.
- Refused without a database, with the reason: SYS_GUID (only the database makes one), another
  namespace than USERENV, and a value which the file does not give.
- `[database.session]` with `connect` is an error when the file is read (the database answers then),
  and so is it without `plsql = "interpreter"`.
- What the interpreter does itself, with the database or without: ORA-02003 for a parameter which is
  not one, the conversion of the length (ORA-01722 with Oracle's details), NULL for a NULL argument or
  a length outside 1 to 4096, the bytes which a length keeps, and the errors of the compilation
  (PLS-00306, PLS-00221, PLS-00321, PLS-00382) ([evidence.md](../../evidence/plsql.md#plsql-session-functions)).
- The Java runtime reads `[database.session]` with the same keys and refuses the same with the same
  messages; it has no interpreter of PL/SQL yet.
- Tests: crates/cobaltite-plsql/tests/cases/session.toml, checked against Oracle Database Free 23.26.4
  (its `database = true` cases run the interpreter with the database); `session_functions_by_the_interpreter`
  (crates/cobaltite-interp/tests/sql); `session_values_of_the_description` (crates/cobaltite-description);
  `database_and_its_session_read_the_same_in_rust_and_java` (crates/cobaltite-java/tests/descriptions.rs).

Host tables in a block (Pro\*COBOL Programmer's Guide 10.2, 6-10 to 6-13) are PL/SQL tables of
`INDEX BY BINARY_INTEGER`: the elements 1 to n of a host table are those of its PL/SQL table, and
the block gives back as many elements as the PL/SQL table has after it.

- A table whose elements the block only gives values is OUT, as with the database: its elements are not there when the block begins, those
  before the last which gets a value come back NULL, and those after it stay in the program. A table which the block only reads stays as it
  was, an empty text too (measured on Oracle Database Free 23.26.4, tests
  `a_host_table_which_a_block_only_gives_values_6_10` of cobaltite-plsql and `a_host_table_which_a_block_only_gives_values_t0656`).
- The block reads and writes `:T(i)` as an element, also in a statement of SQL of the block (as a
  value, or as the target of `SELECT ... INTO`); `:T` alone is the whole table (Pro\*COBOL binds
  it to the table of a subprogram). The interpreter takes `:T(i)` in a block and in the statements
  of the grammar of a block (SQL.kg: `plsqlHostParameter`, and the INTO targets of `comparand` and
  of SELECT).
- The elements are those which the database binds (Pro\*COBOL Programmer's Guide 10.2, 6-11, Table
  6-1): NUMBER for a numeric host table, a CHAR of the bytes of the element for a PIC X one (CHARF;
  19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F), VARCHAR2(8000) for PICX=VARCHAR2, a VARCHAR, and EXEC SQL VAR
  VARCHAR2, STRING, VARCHAR and LONG VARCHAR, and CHAR(2000) for CHARZ and LONG, or the larger sizes of the database for longer elements ([above](#the-interpreter-of-plsql)). A CHARF host variable outside a table is a CHAR of its bytes in a block too.
  - A CHARF element or variable has the value which came, with the trailing blanks of the item;
    what the block gives it is padded to the bytes, and compared blank-padded (measured: for a
    PIC X(4), LENGTH(:T(1)) of "AB  " is 4, and 4 after :T(2) := 'ZZ' and after :C := 'Q').
  - A longer value is VALUE_ERROR, which a handler of the block takes; one which ends the block is
    `USQ051`, as with the database ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
  - The interpreter counts the bytes of a CHAR in the database character set (below), so a block
    which gives such a variable or element a value runs where NLS_LANG is the character set of
    the database (JA16SJIS for both: U+30A2 in a PIC X(4) is X'8341' and two blanks). Where
    they differ, a block which may give it a value is refused before it runs, by `USQ051` at the
    default level and by the interpreter at `measured`, as the larger CHAR which Oracle gives
    PL/SQL then is in no manual; a block which only reads them runs. Tests:
    `a_charf_given_a_value_with_the_interpreter_at_this_database_t0391` (tests/oracle_sjis.rs),
    `a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455` (cobaltite-description).
  - Who is affected: with PICX=CHARF, a program with a host table of STRING, VARCHAR or LONG VARCHAR in a block, which went as CHAR(2000).

    | The program | Was | Is | To do |
    | --- | --- | --- | --- |
    | gives an element a value, `:S(2) := 'ZZ'` | padded with blanks to the end of the item | `ZZ`, then the LOW-VALUE of STRING, or the length 2 of a VARCHAR | nothing, or pad with RPAD in the block |
    | compares an element with a text with blanks behind, `:S(1) = 'A '` | true for `A` | false | RTRIM, or a CHARF host table |
    | passes the table to a parameter TABLE OF VARCHAR2 | ORA-06550 (SQLCODE -6550) | runs; Java refuses it where NLS_LANG and the database are in JA16SJIS | nothing |
    | passes it to a parameter TABLE OF CHAR | ran | ORA-06550 (SQLCODE -6550, PLS-00418), as the type of the table is another | make the parameter a TABLE OF VARCHAR2, or the host table a CHARF: `EXEC SQL VAR S IS CHARF(n)`, or a `PIC X` without EXEC SQL VAR. Java takes only the first |
    | uses it in Java | refused | runs by its elements; as a whole as told above | nothing |

  - Refused before the block runs, by `plsql = "database"`, with NLS_LANG in another set than the database: an element which goes as a CHAR and which is so long that
    Oracle may give the block too small a LENGTH (2846 for 3000 letters, NLS_LANG in US7ASCII). For CHARZ and LONG more than 2000 bytes in US7ASCII, 4000 in JA16SJIS
    (8001 of ASCII characters), 6000 in UTF8 and 8000 in AL32UTF8; for CHARF more than 8001 bytes, but in JA16SJIS. Set NLS_LANG to the set of the database, or let the
    table go as VARCHAR2. A table to which the block only gives values runs, and so do the interpreter and Java with their own variables
    ([evidence.md](../../evidence/sql.md#plsql-char-tables-in-another-set)).
  - A CHAR(2000) element keeps the length of the value which OCI gave it, and of a copy from another
    element of the same table; an assignment of any other value pads it to 2000 characters
    (measured: LENGTH(:T(3)) of "C" is 1; :T(2) := 'ZZ' gives 2000 characters).
  - Tests: `charf_host_variables_by_the_interpreter_guid_c6e97cc3` (cobaltite-interp),
    `a_charf_bind_is_a_char_of_its_bytes_guid_c6e97cc3` and
    `a_charf_host_table_is_a_table_of_char_of_its_bytes_guid_f737a34f` (cobaltite-plsql),
    `the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3` (tests/oracle.rs, with the
    database).
  - Reading an element outside 1 to n is NO_DATA_FOUND. Writing one is ORA-06513 when the block
    gives the tables back, and no bind variable is given back then (measured).
  - The database path (OCI) also gives ORA-01405 when an element after the first is padded to 2000
    characters and the first is not, which no page tells; the interpreter keeps the semantics of
    PL/SQL there ([evidence.md](../../evidence/plsql.md#plsql-host-tables)).
- Statements outside the blocks which have host tables (SELECT INTO, FETCH, INSERT, UPDATE, DELETE,
  MERGE) go where they went before: to the database with `connect`, to the answers of the
  description of the input without it. With `connect` the interpreter executes the blocks, and
  those statements the database.
- Tests: `host_tables_in_blocks_by_the_interpreter` (crates/cobaltite-interp/tests/sql),
  `host_tables_in_blocks` (crates/cobaltite-parser/tests/plsql.rs, the grammar), and
  apps/cobaltite-cli/tests/oracle/hosttab, with the answers, the database, and the interpreter
  beside the database.

The cases of the interpreter, which Oracle Database runs as well, are in
`crates/cobaltite-plsql/tests/cases/*.toml`; a second implementation can run them too. Each `[[case]]` has:

| key | meaning |
|---|---|
| `name`, `manual` | what it shows, and the release and page of the manual |
| `block` | the text of the block, with bind variables `:1`, `:2` ... in the order of their first places |
| `binds` | one for each bind variable, in that order: `type = "number"`, `"text"`, `"date"` (`YYYY-MM-DD HH:MI:SS`), `"boolean"` (`TRUE`, `FALSE`) or `"raw"` (hexadecimal characters), `value` as text, left out for NULL |
| `gives` | what the bind variables are after the block: `{ value = "..." }`, `{}` for NULL |
| `error`, `message` | the ORA code, and the lines of its message; a line ending in `...` is the beginning of a line, and a last line `...` stands for any lines after |
| `refused` | a part of the `not supported yet` message; Oracle Database does not run the case |
| `oracle = false` | a case which the manual decides and Oracle Database Free 23.26.4 does otherwise; Oracle Database does not run it |
| `database = true` | a case whose SQL needs a database: the interpreter runs it with Oracle Database, and the statements `setup` and `cleanup` at the top of the file make and drop its tables |

## The interpreter of T-SQL

Researched, not planned now: the user shelved the implementation, and the design below is kept for when it is taken up. It is an interpreter of T-SQL for the stored procedures of SQL Server which an OpenESQL program calls with `CALL` or `EXECSP` (iaq1742951816041, gmc1742952483983). It would follow the model of the PL/SQL interpreter, in a crate of its own. Research, scope, versions, tests and refusals: [evidence.md](../../evidence/sql.md#tsql).

- `[database] tsql = "database" | "interpreter" | "mock"` (proposed name), as `plsql` is for Pro\*COBOL. `"interpreter"` needs `kind = "sqlserver:2017"`, `"sqlserver:2019"`, `"sqlserver:2022"` or `"sqlserver:2025"`. These are the versions of the Transact-SQL reference on Microsoft Learn and the versions OpenESQL of Visual COBOL 12.0 was tested with (txg1742951277566).
- The interpreter runs the body of the procedure: variables, IF and WHILE, RETURN, EXECUTE of other procedures, TRY...CATCH, RAISERROR, THROW and PRINT, the built-in functions of its version. The statements of SQL in the body, temporary tables included, go to the database with `connect` and to the answers without it. There is no SQL engine of our own.
- The procedure gives the program the return status (`:R = CALL`), output parameters, result sets (a cursor of the CALL, `GET NEXT RESULT SET`) and messages. They follow SQL Server's rules: PRINT is SQLSTATE 01000, RAISERROR of severity 11 or more is 42000 (SQLCODE 1 and -10000 by OpenESQL's rule, fne1742952527671). These SQLSTATEs come from pages of SQL Server Native Client for 2017 and 2019; for 2022 and 2025 they are an inference.
- Refused from the start: RETURN of NULL (no page gives the SQLSTATE of its warning), cursor output parameters, the output host variables of a procedure called as a cursor, the SQLSTATE of THROW and of errors that the interpreter raises itself, and comparing texts without a database except in a binary collation.
