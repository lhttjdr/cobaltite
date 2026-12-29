# Pro*COBOL and OpenESQL

English · [简体中文](../../zh/dialects/compatibility-notes/procobol.md) · [日本語](../../ja/dialects/compatibility-notes/procobol.md)

Part of [Notes on the versions table](README.md). Related: [all docs](../../README.md)

<a id="note-17"></a>

## Note 17: what is executed of Pro\*COBOL

The same for each version. Without a database, the answers of the description stand for it; with `[database]` an Oracle Database executes the statements (below).

Executed:

- queries, cursors (also scrollable ones, and `WITH HOLD`);
- `INSERT`, `UPDATE`, `DELETE` and `RETURNING`, host tables and `FOR`, `VARCHAR` and `EXEC SQL VAR`, indicators;
- dynamic SQL of methods 1 to 4 and ANSI dynamic SQL;
- `COMMIT`, `ROLLBACK` and savepoints, `WHENEVER`, `CONNECT` and `AT`;
- the pseudotypes as host variables, `ALLOCATE` and `FREE` (also of tables), runtime contexts, `ENABLE THREADS`;
- the statements of LOBs with BFILEs from the description, and cursor variables which a block of PL/SQL opens with the rows of its answer;
- the flags of `SQLWARN` (also from an answer) and a text cut in characters for `PIC N`;
- a NUMBER as characters in a character host variable (4-8 of 12.2);
- the SQLCA which MODE=ORACLE needs in the scope of each statement (GLOBAL with NESTED=YES, EXTERNAL from `SQLCA.ANX`);
- the types of bytes VARCHAR, VARRAW, RAW, LONG RAW, LONG VARCHAR and LONG VARRAW for a `PIC X` in ANSI dynamic SQL;
- the options in [Options of Pro\*COBOL](../../using/input/procobol-options.md#options-of-procobol), with ASSUME_SQLCODE, DBMS, PICX, SELECT_ERROR, COMMON_PARSER, DEFINE, NESTED and ORACA. With ORACA=YES the ORACA is filled after each statement: the text, the file and the line of the statement; the statistics of the cursor cache are not known after COMMIT and ROLLBACK, as there is no database;
- the routines of SQLLIB `SQLGLM`, `SQLGLS`, `SQLADR`, `SQLPRC`, `SQLPR2`, `SQLNUL` and `SQLROWIDGET` (with a runtime context, or the default one as a null address or 0 `BY VALUE`, [input.md](../../using/input/sql.md#sqlrowidget)); and method 4 with its SQLDA works in compiled programs too.

Refused, with the reason:

- what the manual calls an error of LOBs and cursor variables without saying which;
- cursor variables in dynamic SQL, which the manual does not support;
- those in [Statements of Pro\*COBOL which are refused](../../using/input/sql.md#statements-of-procobol-which-are-refused). Of those, the first two were looked for again on docs.oracle.com on 2026-12-21 (Pro\*COBOL 26ai to 9.2, Pro\*C/C++ 26ai, Pro\*FORTRAN Supplement 21c, SQL Language Reference 26ai, Administrator's Guide 19c, Oracle Call Interface Programmer's Guide), with nothing found (pages in [evidence.md](../../evidence/sql.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)). A subquery over more than one table as the table of DML is not refused: the answer or the database decides.

### Blocks of PL/SQL

A block of PL/SQL is executed as a `CALL` is, by its answer; the PL/SQL in it is not. Its structure is parsed, by the syntax diagrams of chapter 14 of the PL/SQL Language Reference 26 (text which does not fit them is reported as unknown), to find its tables and what it does with its host variables (see [Finding dynamic SQL](../../using/input/README.md#finding-dynamic-sql)).

Not even its assignments and control flow are executed here, as the guides put the block in the database:

- The program sends "an entire block" to the server (Programmer's Guide 10.2, 6-2, C-2).
- Oracle checks the length fields of VARCHAR host variables "when entering a PL/SQL block" (6-1).
- Precompiling it needs SQLCHECK=SEMANTICS with USERID, so that Pro\*COBOL checks it against a database (6-2).

What PL/SQL does is left to the PL/SQL User's Guide and Reference, which the guides refer to; reference/oracle has its releases and those of the PL/SQL Language Reference after it, but running PL/SQL by them is still open. So the answer, which stands for the database, tells what a block does.

### With a database

With `[database]` an Oracle Database executes the statements instead, and the block with them, in the interpreter and compiled programs; what is executed there, and what is still refused, is in [A database for Pro\*COBOL](../../using/input/databases.md#a-database-for-procobol). Tests: `apps/cobaltite-cli/tests/oracle`, with `tools/oracle-test.sh`.

### SQLERRD(3)

SQLERRD(3) is the same with answers and with a database:

- 0 after `OPEN` ("zeroed after an OPEN statement", Programmer's Guide 10.2, 8-9; 23, 8-9).
- 1 after a block of PL/SQL ("set to 1, not the actual number of rows fetched", 10.2, 8-9; 23, 8-11, told for a block which fetches several rows).
- 0 after `CONNECT`, `COMMIT`, `ROLLBACK`, `SAVEPOINT`, `PREPARE` and `CLOSE`, a reading which the manuals do not tell: they process no rows, and SQLERRD(3) has "the number of rows processed by the most recently executed SQL statement" (checked: Pro\*COBOL 8.0.5, 9.2, 10.2, 12.2 and 23, Pro\*C/C++ 11.2, Precompilers 1.8).
- 0 after a definition statement, `LOCK TABLE`, `SET TRANSACTION`, `GRANT` and the like, by the same reading.
- After an error in an `INSERT`, `UPDATE`, `DELETE`, `FETCH` or `SELECT INTO` with host tables, the rows before that of the error, which `FETCH` and `SELECT INTO` put into the host tables (10.2, 7-6, 8-9).
- After any other statement which failed it is "undefined" (10.2, 8-9; 23, 8-9), so it is not known: `USQ118`. A program which looks at it then ends ([SQLERRD(3) after an error](../../using/input/sql.md#sqlerrd3-after-an-error)).
- After `CREATE TABLE ... AS SELECT` the rows processed (README of 10.1 and 11.1, bug 414298): `row-count` of the answer; with a database it is not known.
- After `CALL`, `CREATE MATERIALIZED VIEW ... AS SELECT` and `EXPLAIN PLAN` the guide does not tell which rows count: `USQ119`, with the same end.

Open work on Pro\*COBOL is kept in the work ledger, not here.

<a id="note-18"></a>

## Note 18: what each version of Pro\*COBOL has

The manuals differ in what each version has: 8.0.5 has cursor variables, but no LOBs, `SQL-CONTEXT`,
`SQL-ROWID` or ANSI dynamic SQL; 8.1.5 has them, and runtime contexts, but says "Multithreaded
applications are not supported in Pro\*COBOL"; 8.1.6 adds `ENABLE THREADS` and THREADS=YES. From 11.1
on, `COMMON_PARSER=YES` does not take a host variable without a colon in `INTO`; its default, `NO`, is
taken here unless `--precompiler-option COMMON_PARSER=YES` is given, which refuses it. With DBMS=V7 or V8
a host table without indicators which gets a text too long is cut from 8.1 on (8.1.5 to 26, 7-4 of 10.2), and
refused with the release 8.0, whose guide has ORA-01406 for it (8.0.5, 10-6), which is not done yet.

What strict mode reports with `--sql oracle:V` for a version before the one which brought it (each guide's
appendix of embedded SQL statements, and its "What's New"):

- 1.8 (Precompilers 1.8, appendix F) and 8.0.5 (Table F-1, F-2 and F-3) have the same 23 statements;
  `ALLOCATE` of a cursor variable came with 1.7 (Pro\*COBOL 1.8 Supplement).
- 8.0.5: `WITH HOLD` of `DECLARE CURSOR` ("Starting with Pro\*COBOL 8.0", 8-5 of the 8.0.5 guide; the
  Precompilers 1.8 have no `HOLD`).
- 8.1.5: `CALL`, `CONTEXT ALLOCATE`, `FREE` and `USE`, the descriptors of ANSI dynamic SQL (`ALLOCATE`,
  `DEALLOCATE`, `GET` and `SET DESCRIPTOR`, and a descriptor named by a literal, a host variable or after
  `SQL`), `FREE` and the LOB statements (appendix F of the 8.1.5 guide, F-1 to F-4); with 8.1.3, which has no
  guide of its own, the LOB pseudotypes, `SQL-ROWID`, `RETURNING` and `IN SYSDBA MODE` (9.2 guide,
  pp. xl and xli); `WHENEVER ... DO CALL` (p. xxxix); `SQL-CONTEXT` (4-35 of the 8.1.5 guide). An Oracle
  descriptor, a COBOL item as in `USING DESCRIPTOR BIND-DSC`, is in 8.0.5 too (11-29 of its guide).
- 8.1.6: `ENABLE THREADS` (9.2 guide, p. xxxviii).
- 11.1: scrollable cursors, `SCROLL` and the orientations of `FETCH` (5-14 of the 11.2 guide), and the
  array syntax of Db2, `FOR :n ROWS` of `INSERT` and `ROWSET` of `FETCH` (Table 7-3, 7-19); the syntax of
  SQL99 in `SELECT`, `INSERT`, `DELETE`, `UPDATE` and `DECLARE CURSOR` with COMMON_PARSER=YES (2-8 and
  14-13 of the 11.1 guide), of which the guide names only the joins: a `JOIN` outside PL/SQL. The other
  forms of SQL99 are reported by the SQL Reference of each release, and from 11.1 without
  COMMON_PARSER=YES those new in SQL99 ([input.md](../../using/input/sql.md#sql99-in-the-sql-of-procobol)).
- Oracle's own SQL in these statements, by the SQL Reference of each release: `SAMPLE` (8.1.5),
  `ORDER SIBLINGS BY` and `INSERT ALL` (9.0), `AS OF` (9.2), `VERSIONS BETWEEN`, `MODEL`, `NOCYCLE` and
  `CONNECT_BY_ROOT` (10.1), `LOG ERRORS` (10.2), `PIVOT`, `UNPIVOT` and `SKIP LOCKED` (11.1), the recursive
  `WITH` (11.2), `LATERAL`, `APPLY`, `FETCH FIRST`, `MATCH_RECOGNIZE`, `IS JSON` and `JSON_TABLE` (12.1),
  `WINDOW` (20), `GRAPH_TABLE`, `SELECT` without `FROM`, the joins of `UPDATE` and `DELETE`, `OLD` and `NEW`
  in `RETURNING`, `GROUP BY ALL` and `SET`, `BY NAME` and several rows of `VALUES` in `INSERT` (23), `QUALIFY` and `JOIN TO ONE` (26), `PARTITION FOR` (11.1), `PERIOD FOR` (12.1), a table
  function without `TABLE` (18), `VALUES` in `FROM` (23) ([input.md](../../using/input/sql.md#oracles-own-sql-in-procobol)).
- 12.2: names of database objects of up to 128 bytes, before it 30 ("Changes in This Release" of the
  12.2 guide, p. xxviii; Release Notes 12.2, p. 1). Host variables and the names of cursors and
  statements "can be any length", of which the first 30 (31 for cursors) count (2-5, 6-22 of 10.2).
- 23: `BOOLEAN` of `EXEC SQL VAR` ("New Features in Pro\*COBOL Release 23c", 1-2, and 5.4 of the 23
  guide).
- 23.6: `REQUEST BEGIN` and `REQUEST END` ("Changes in Pro\*COBOL" and 5.10 of the 26 guide).
- 26 (23.26.1): `SQL-VECTOR` (4.1.4 and 4.1.4.11 of the 26 guide).

The columns of `DECLARE TABLE` have the built-in data types of Oracle (E.17 of the 26 guide), which
came with the database, by the SQL Reference of each release:

- 1.8: `CHAR`, `DATE`, `LONG`, `LONG RAW`, `MLSLABEL`, `NUMBER`, `RAW`, `ROWID` and `VARCHAR2` ("Internal
  Datatypes", chapter 3 of the Precompilers 1.8 Programmer's Guide). `FLOAT`, which the Oracle8 SQL
  Reference 8.0 calls an ANSI datatype (2-12), and the other ANSI and Db2 types are not reported.
- 8.0.5: `NCHAR` and `NVARCHAR2` (2-8, 2-9 of the Oracle8 SQL Reference 8.0), `BLOB`, `CLOB`, `NCLOB`
  and `BFILE` (2-17, 2-18). It is the last with `MLSLABEL` (2-20), which the SQL Reference 8.1.5 has only
  as a reserved word: from 8.1.5 on it is reported.
- 8.1.5: `UROWID` (2-23 of the Oracle8i SQL Reference 8.1.5).
- 9.0: `BYTE` or `CHAR` after the size (character_datatypes::=, 2-3 of the Oracle9i SQL Reference
  9.0.1), `TIMESTAMP` with or without `[LOCAL] TIME ZONE` (2-20), `INTERVAL YEAR TO MONTH` and `INTERVAL
  DAY TO SECOND` (2-22).
- 10.1: `BINARY_FLOAT` and `BINARY_DOUBLE` ("Floating-Point Numbers", 2-14 of the SQL Reference 10g
  Release 1).
- 20: `JSON` ("JSON Data Type", 2-31 of the SQL Language Reference 20c); its modifiers `OBJECT`, `ARRAY`
  and `SCALAR` are taken as in 23 (p. 30 of chapter 2).
- 23: `BOOLEAN` or `BOOL` ("Boolean Data Type", p. 34 of chapter 2 of the SQL Language Reference 23ai)
  and `VECTOR` ("Vector Data Type", p. 39).

The pseudocolumn `ROWLABEL` of Trusted Oracle (Table 3-2 of the Precompilers 1.8 Programmer's Guide;
expr_form_I, 3-79 of the Oracle8 SQL Reference 8.0) is reported from 8.1.5 on, whose SQL Reference does
not have it. `BULK COLLECT` before `INTO` is reported in any version outside PL/SQL: it is of PL/SQL
("BULK COLLECT Clause" of the PL/SQL Language Reference 26), and the embedded `SELECT`, `FETCH` and
`RETURNING` have `INTO` alone (E.54, E.26, E.18, E.30 and E.56 of the 26 guide).

The statements of 9.0 to 23 are the same as those before (appendix E of each guide). Where the
precompiler is not that of Oracle, its pseudotypes are reported, whatever the dialect.

### The clauses of JSON_VALUE, JSON_QUERY and JSON_EXISTS

The three functions have rules of the grammar, so each clause is reported by the SQL Language
Reference of the release that first has it. The functions themselves came with 12.1 (7-162, 7-147,
6-24 of its SQL Language Reference). `JSON_VALUE` and `JSON_QUERY` are reported only with a clause, as a
plain call may be a function of the user (test `oracle_sql_of_pro_cobol`).

- 12.2: `ON EMPTY` of `JSON_VALUE` and `JSON_QUERY`, `EMPTY ARRAY` and `EMPTY OBJECT`, `PASSING` of
  `JSON_EXISTS`, the `DATE`, `TIMESTAMP` and `SDO_GEOMETRY` return types (7-176, 7-161, 6-33).
- 18: the `CLOB` return type of `JSON_VALUE`, `CLOB` and `BLOB` of `JSON_QUERY`, `TRUNCATE` in the size
  of `VARCHAR2` (7-173, 7-158).
- 19: an object type as return type and `ON MISMATCH` of `JSON_VALUE`, `ON EMPTY` of `JSON_EXISTS`
  (pages 180 and 26 of the 19c book).
- 20: `ALLOW` and `DISALLOW SCALARS`, `TRUNCATE TIME` and `PRESERVE TIME` (7-170, 7-193 of 20c).
- 21: `ALLOW` and `DISALLOW BOOLEAN TO NUMBER`, `TRUNCATE` after the size, `ON MISMATCH` of
  `JSON_QUERY` (7-190, 7-167).
- 23: `TYPE (STRICT | LAX)`, `KEEP` and `OMIT QUOTES`, the `BOOLEAN` return type of `JSON_VALUE`, the
  `JSON` and `VECTOR` return types and `PASSING` of `JSON_QUERY` (pages 229 and 195 of 23ai).

### The other SQL/JSON functions

Each of the other SQL/JSON functions and conditions has a rule of the grammar, shared by SQL and by
blocks of PL/SQL. Each function and each of its clauses is reported by the SQL Language Reference of
the release whose diagram first has it (reference/oracle/sql-img-text-12.1 to 26; test
`versions_of_pro_cobol`). A function that is reported is reported once, at its name, and its clauses
are not reported again.

The functions themselves:

- 12.1: `JSON_TABLE` (7-154), `IS JSON` (6-21) and `JSON_TEXTCONTAINS` (6-27).
- 12.2: `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_DATAGUIDE`, `JSON_OBJECT` and `JSON_OBJECTAGG` (7-153 to 7-159).
- 18: `JSON_EQUAL` (6-27 of 18c).
- 19: `JSON_MERGEPATCH`, `JSON_SERIALIZE` and `JSON_TRANSFORM` (pages 151, 165 and 177 of chapter 7, E96310-34).
- 20: `JSON_SCALAR` (7-176).

A call with only expressions in its parentheses may be a function of the user, so it is reported only
with a clause, as for `JSON_VALUE` ([input.md](../../using/input/sql.md#oracles-own-sql-in-procobol)). `JSON_TABLE`,
`JSON_OBJECTAGG`, `IS JSON`, `JSON_EQUAL` and `JSON_TEXTCONTAINS` always are, as no call of a user's function has
their form.

Their clauses:

- 18:
  - `STRICT` and `WITH UNIQUE KEYS` of `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_OBJECT` and `JSON_OBJECTAGG`
    (7-147 to 7-156 of 18c).
  - The `CLOB` return type of `JSON_ARRAY` and `JSON_OBJECT`, and the `BLOB` return type.
  - In `JSON_TABLE`: a column without a type, `TRUNCATE`, a path of dots, `ON EMPTY` of a column other than
    `EXISTS`, and `NESTED` without `PATH` (7-164, 7-165).
- 19:
  - In `JSON_OBJECT`: `*`, the columns of a table (`T.*`) and `key : value`. Also `JSON { ... }`
    (json_object::=, page 152 of 19c).
  - `JSON_TABLE` without a path, its `ON EMPTY`, and `ON EMPTY` of an `EXISTS` column (page 166).
  - The format and flag of `JSON_DATAGUIDE` (page 149).
- 20:
  - The `JSON` return type and `WITH TYPENAME`.
  - `JSON [ ... ]` (7-154 of 20c).
  - `PASSING` of `JSON_TRANSFORM` (7-190).
  - `ALLOW` and `DISALLOW SCALARS` of a column of `JSON_TABLE` (7-179).
- 21:
  - `ALLOW` and `DISALLOW SCALARS` of `IS JSON` (6-26 of 21c).
  - `ON MISMATCH` of a column of `JSON_TABLE` (7-176).
- 23:
  - `FILTER (WHERE ...)` of `JSON_ARRAYAGG` and `JSON_OBJECTAGG` (pages 182 and 193 of 23ai).
  - A query in `JSON_ARRAY` (page 179). It is not taken for a scalar subquery of SQL99.
  - `ORDERED` of `JSON_SERIALIZE` (page 203).
  - `ON ERROR` and `EMPTY STRING ON NULL` of `JSON_SCALAR` (page 202).
  - The `BOOLEAN` and `VECTOR` return types of `JSON_TRANSFORM` (page 216).
  - Its operations other than `REMOVE`, `INSERT`, `REPLACE`, `APPEND`, `SET`, `RENAME` and `KEEP`, which are
    those of 19 to 21 (operation::=, page 217).
  - The modifiers of `IS JSON`, its arguments in parentheses and `VALIDATE` (page 30).

In a block of PL/SQL, an SQL/JSON function with a clause is reported as those of PL/SQL: from 12.2 on,
or from the release of its first clause if that is later.

The PL/SQL Language Reference does not allow some of these functions in an expression of PL/SQL, only in
its statements of SQL ("SQL Functions in PL/SQL Expressions"). The lists of the versions:

- 12.2 (2-46): `JSON_ARRAYAGG`, `JSON_OBJAGG` (`JSON_OBJECTAGG`), `JSON_TABLE` and `JSON_TEXTCONTAINS`.
- 18 and 19 (2-47 of 18c): the same and `JSON_EQUAL`.
- 20 (3-47), 21 (3-46), 23 and 26: `JSON_ARRAYAGG`, `JSON_DATAGUIDE`, `JSON_MERGEPATCH`, `JSON_OBJECTAGG`,
  `JSON_TABLE`, `JSON_TRANSFORM` and `JSON_TEXTCONTAINS`. `JSON_EQUAL` is no longer in the list.

Strict mode reports such a function in an expression of PL/SQL, outside its statements of SQL, with the
page of the version:

- `JSON_OBJECTAGG` and `JSON_TABLE` from 12.2.
- `JSON_ARRAYAGG` from 12.2, with a clause.
- `JSON_MERGEPATCH` and `JSON_TRANSFORM` from 20, with a clause.

Not reported:

- `JSON_TEXTCONTAINS`, `JSON_EQUAL` and `JSON_DATAGUIDE` in an expression of PL/SQL. Their calls have only
  expressions, so they may be functions of the user, which in PL/SQL may also give a `BOOLEAN`.
- A plain call of `JSON_ARRAYAGG`, `JSON_MERGEPATCH` or `JSON_TRANSFORM` there, for the same reason.
- `JSON(expr)` and `JSON_ID`, whose calls are those of any function.

<a id="blocks-of-plsql-by-version"></a>

### Blocks of PL/SQL by version

In a block of `EXEC SQL EXECUTE`, strict mode reports what came with a later release of PL/SQL, and in
every version what an anonymous block cannot have (test `versions_of_pro_cobol`). The pages are those of
the "What's New" or the chapter of each book: the PL/SQL User's Guide and Reference to 10.2, the PL/SQL
Language Reference from 11.1.

Not in an anonymous block, in any version (PL/SQL Language Reference 26, chapter 14 unless another is
named; the subprograms of the block of `EXECUTE` are all nested):

- `PIPELINED` (page 137), `PARALLEL_ENABLE` (134), `RESULT_CACHE` (153).
- `ACCESSIBLE BY`, `DEFAULT COLLATION` and `AUTHID` (page 3 of chapter 9; 141).
- A call specification, `LANGUAGE`, `MLE` or `EXTERNAL` (page 26).
- `PRAGMA DEPRECATE` (58), `RESTRICT_REFERENCES` (151), `SERIALLY_REUSABLE` (164),
  `SUPPRESSES_WARNING_6009` (180).
- `PRAGMA AUTONOMOUS_TRANSACTION` in a nested block (Example 7-45, page 56 of chapter 7); in the block
  itself or a nested subprogram it is allowed (page 11).

What came with each release, reported in the versions before it:

- 8.0: nested tables and `VARRAY` (4-5), the LOB types (2-19), `NCHAR` and `NVARCHAR2` (2-17). PL/SQL 2.3,
  of Pro\*COBOL 1.8, has only the tables `INDEX BY BINARY_INTEGER`.
- 8.1.5: `EXECUTE IMMEDIATE` (11-58), `OPEN FOR` a string (10-5), `FORALL` (4-32), `BULK COLLECT` (4-34),
  `SQL%BULK_ROWCOUNT` (4-36), `NOCOPY` (5-63), `PRAGMA AUTONOMOUS_TRANSACTION` (5-53).
- 8.1.6: `RETURNING INTO` of `EXECUTE IMMEDIATE` (11-61), `LIMIT` of `FETCH` (4-39), `DETERMINISTIC`
  (7-6).
- 9.0: `CASE` statements and expressions (4-5, 2-31), `TIMESTAMP` and `INTERVAL` (3-15), the datetime
  literals (2-9), `EXTRACT` (3-21), `CHAR` and `BYTE` after the size (3-5), `PIPE ROW` (8-35),
  `SAVE EXCEPTIONS` and `SQL%BULK_EXCEPTIONS` (5-38), `BULK COLLECT` of `EXECUTE IMMEDIATE` (11-12),
  `MERGE` (13-117).
- 9.2: `INDEX BY PLS_INTEGER` and `VARCHAR2` (5-4, 5-8), `TREAT` (p. xxxi), records in `INSERT` and
  `UPDATE` (5-61, 5-62).
- 10.1: `INDICES OF` and `VALUES OF` (11-8), `BINARY_FLOAT` and `BINARY_DOUBLE` and their literals (3-3),
  the comparisons of collections (5-16), `MULTISET UNION`, `INTERSECT` and `EXCEPT` (5-13).
- 10.2: conditional compilation, `$IF`, `$ERROR` and `$$name` (2-31).
- 11.1: `CONTINUE` (13-31), `PRAGMA INLINE` (13-73), `SIMPLE_INTEGER`, `SIMPLE_FLOAT` and
  `SIMPLE_DOUBLE` (3-3).
- 12.1: `PRAGMA UDF` (13-115).
- 12.2: `PRAGMA COVERAGE` (13-46), static expressions as sizes (2-49), and `JSON_VALUE`, `JSON_QUERY` and
  `JSON_EXISTS` with a clause, which are SQL operators in PL/SQL from 12.2 (p. xxxix, 2-46).
- 18: indexed choices of qualified expressions (5-18).
- 20: iterator choices of qualified expressions and the extended iterators of `FOR` (1.1.2, 1.1.1).
- 21: `OTHERS =>` of qualified expressions (6-18).
- 23: lists of values and dangling predicates after `WHEN` (1-4, 3-44), `VECTOR` (4-15).

Not reported, as the text cannot tell them from what came before:

- The methods `EXTEND`, `TRIM` and `LIMIT` (8.0): they may be fields of a record. The tables of 2.3 have
  `EXISTS`, `COUNT`, `FIRST`, `LAST`, `PRIOR`, `NEXT` and `DELETE`, and a nested table or `VARRAY` of a
  block is declared, and so reported, in it.
- `typemark(expr)` and `typemark()` (21): they are calls.
- A single expression after `IN` (20): it is a cursor or an expression.

<a id="note-19"></a>

## Note 19: OpenESQL

Each statement of 埋め込み SQL 文 (HRDBRHESQLOE01) is parsed, with the formats of its syntax and the examples of its pages (the test `openesql` of the parser). What OpenESQL shares with Pro\*COBOL and Db2 is one grammar. Without `sql = "openesql"`, `cobaltite run` refuses what is only of OpenESQL.

The statements and forms parsed:

- `EXECSP`, `QUERY ODBC`, `BEGIN TRAN`, `SAVE TRANSACTION`, `GET NEXT RESULT SET`, `RESET CONNECTION`, `SYNCPOINT`, `GET HDBC`, `GET HENV`, `BIND`, `GET` and `UNBIND CONNECTION`;
- `INTO` before an `INSERT`, `UPDATE` or `DELETE` with the `OUTPUT` of SQL Server, and `FOR` before `AT`;
- the options of `DECLARE CURSOR`, its cursors of stored procedures, of `QUERY ODBC` and of `OUTPUT`;
- `:R = CALL` and named and directed parameters;
- the six formats of `CONNECT` with `WITH PROMPT` and `RETURNING`;
- `SET AUTOCOMMIT`, `CONCURRENCY`, `OPTION`, `SCROLLOPTION`, `TRANSACTION ISOLATION`, `TRACELEVEL` and `ERRORMAP`, and `SET :H = CURRENT CONNECTION`, `CURRENT DATABASE` and `OPTION`;
- `GET CURRENT DIAGNOSTICS`, `DESCRIBE CURSOR`, `FETCH PREVIOUS`;
- `WHENEVER ... PERFORM` without `DO`, `ROLLBACK TO` without `SAVEPOINT`, `TRAN` of `COMMIT` and `ROLLBACK`;
- `INSERT` without `INTO`, and `INTO` after `FROM`, as in the example of `SET OPTION`.

The example of `QUERY ODBC` has `TABLETYPE` where its syntax has `TYPE`; both are taken. The semantics know which host variables these statements set (`GET HDBC`, the result of `CALL`, `RETURNING` of `CONNECT`), and `WHENEVER ... PERFORM` performs the paragraph, as `DO PERFORM` does.

The directive `SQL` of Micro Focus in the source chooses OpenESQL too, as `DBMAN=ODBC` is its default for native code (HRDBRHSQLO0H); what its options do is in [input.md](../../using/input/openesql.md#openesql).

### What is executed

With it, these statements are executed with the answers of the description, as the others are ([input.md](../../using/input/openesql.md#openesql)), and the built-in `SQLCA` is that of the page SQLCA データ構造体 (HRDBRHESQL15):

- `BEGIN TRAN`, `SYNCPOINT`, `RESET CONNECTION`, `BIND` and `UNBIND CONNECTION`, `SAVE TRANSACTION`, `TRAN` of `COMMIT` and `ROLLBACK`, and the settings of `SET` get `sqlcode`, or what `other-sql` says.
- `SET :H = CURRENT CONNECTION`, `GET HDBC`, `RETURNING` of `CONNECT`, `INTO` before an `INSERT`, `UPDATE` or `DELETE` with `OUTPUT`, and `:R = CALL` get a row; `EXECSP` and named and directed parameters are those of a `CALL`.
- A cursor can be of a stored procedure, of `QUERY ODBC` or of `OUTPUT`; `KEYSET`, `DYNAMIC` and `STATIC` scroll, and `FORWARD` does not (SET SCROLLOPTION).
- `AT` after `FOR` is that of the statement, and `FOR` before `SELECT ... INTO` is as with Pro\*COBOL: as many rows as the smallest of the tables, of `FOR` and of the rows (SELECT INTO).
- `WHENEVER SQLWARNING` is the SQLCODE +1, and another positive one than 100 is none of the conditions (WHENEVER).
- A `SELECT ... INTO` which finds more rows keeps the first, with +1, `21000` and `SQLWARN4`, as without `CHECKSINGLETON`, `NOCHECKSINGLETON` and `ANSI92ENTRY` (SELECT INTO, CHECKSINGLETON).
- `FETCH` puts the rows which it got into `SQLERRD(3)` (FETCH).
- `SQLERRD(1)` and `SQLERRD(2)` are the number and the severity of an error of the server, which the description does not give: a program which looks at them is refused.
- `CALL` with tables calls the procedure as if once for each row, of all of them or as many as `FOR` says, and one argument which is a table makes all others tables (ストアド プロシージャおよび結果セットの操作). `CALL` with only some arguments tables, or with tables and a return value, is refused.
- `GET NEXT RESULT SET` gives 0 while there is another result set and 100 and `02000` after the last (GUID-B5756FC8; the answer of `OPEN` has them in `result-sets`, [input.md](../../using/input/openesql.md#openesql)); `AT` before it is refused.
- `SET AUTOCOMMIT ON` and `OFF`, and the directives `AUTOCOMMIT`, `TRANSACTION=AUTO` and `ESQLVERSION=2.0`: in autocommit mode each statement is committed after it, until `BEGIN TRANSACTION`; whether that closes the cursors which are open no page tells, so a `FETCH` of one then needs an answer of its own (HRDBRHSQLO06, GUID-89019343, [input.md](../../using/input/openesql.md#openesql)).

Still refused, as the pages leave it open:

- `FOR` before `EXECUTE IMMEDIATE`, which has no host variables;
- `QUERY ODBC` and `OUTPUT` without a cursor or `INTO`;
- `FETCH PREVIOUS`, which the page of FETCH has beside `PRIOR` as 一つ前の行 and 前の行.

Refused as they cannot be done here:

- `WITH PROMPT`, which asks in a dialog;
- `DATASET`, only for the OpenESQL Managed Runtime;
- `DESCRIBE CURSOR`, as the SQLDA of OpenESQL is not executed.

Searched on the web (2026-12-17) for these:

- "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded SQL": the English pages have the same words; Informix has them as synonyms, which is not the manual of OpenESQL.
- "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus": CLOSE_ON_COMMIT and the AUTOCOMMIT directive of Visual COBOL; Ingres, another product, commits at CLOSE.
- "Micro Focus OpenESQL CALL "FOR :host_integer" stored procedure host arrays": the page of stored procedures, which is now in reference.

Searched on the web (2026-12-17) for what the manual leaves open, with "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" and "Micro Focus OpenESQL "SET :host_variable" "OPTION" DATEDELIM embedded SQL":

- The results show the same example with `TABLETYPE` in the English pages of Visual COBOL 3.0 and 6.0 on microfocus.com.
- Nothing was found on what `SET :H = OPTION` with a value means, nor on the character of `DATEDELIM` without quotes, which is not taken.

### Strict mode

With `--strict` and `sql = "openesql"` the statements are checked against their syntax diagrams: the 50 of the HRDBRHESQL pages and the 12 of the other pages under 埋め込み SQL 文 (`SAVEPOINT`, `SAVE TRANSACTION`, `RELEASE SAVEPOINT`, `RESET CONNECTION`, `GET DIAGNOSTICS`, `DECLARE STATEMENT`, `INTO`, `SET host_variable`, `GET NEXT RESULT SET`, `SYNCPOINT`, `PERSIST` and `SET ERRORMAP`), each transcribed once in `crates/cobaltite-parser/tests/diagrams/openesql` (the test `diagrams_of_open_esql`).

Each sentence which a diagram makes is taken; for this `PERSIST` and `SET :H OPTION` without `=` (the example of SET host_variable) were added to the grammar.

What the grammar takes beyond the diagrams, where no other of these pages has it either, is reported:

- `FOR` where the page does not draw it (`OPEN`, the positioned `DELETE`, a statement in `DECLARE CURSOR`, which "FOR 句を使用しないでください" of HRDBRHESQL04), and `FOR` with a number;
- `AT` where the page does not draw it, `AT` with a host variable (HRDBRHESQL09) or before `FOR`;
- in the statements which OpenESQL processes itself, what other precompilers have: the options of Db2 in `DECLARE CURSOR` and `FETCH`, cursor variables, `INTO` of `OPEN`, `CALL` and `EXECUTE`, ANSI dynamic SQL, `WHENEVER ... STOP`, `DO` and `GO TO`, `COMMIT HOLD`, `COMMENT` and `FORCE`, the options of `CONNECT` of Pro\*COBOL, a `SET` of a register (HRDBRHESQL0H: the `SET` of a database goes through `EXECUTE IMMEDIATE`), and options of `SET OPTION` and items of `GET DIAGNOSTICS` which the pages do not have.

The `flagged:` lines of the specs are the samples, with the pages. SQL which goes to the driver is not checked: the query, a condition, the values of `INSERT`, and a statement which no page has, as `CREATE TABLE`.

Where a diagram is drawn otherwise than its page means, the spec says so in its `note`:

- `:result_hvar` of `CALL` and `EXECSP` without `=`;
- `OPTIMIZE FOR n ROWS` of `DECLARE CURSOR` drawn as a fourth query;
- the value of `SET OPTION`;
- `select_list` of SELECT INTO, drawn as optional, is required (`known:` of HRDBRHESQL0Ta).

The keywords of OpenESQL (HRDBRHESQL14: 130 of its own, 239 of ODBC; BKDBDBESQLS010) are reported as names of cursors, of prepared statements (of `PREPARE`, `EXECUTE` and `DESCRIBE`) and of database objects (the test `reserved_words_of_open_esql`).

### The other versions

The pages of the other versions are compared with those of 11.0: Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.1 to 12.0 in `reference/micro-focus`, in Japanese and English, by the page of each statement; a version is both products of its number. Each diagram has the versions in which it is drawn the same way, and one which differs has its own spec, `<id>@<versions>.ebnf` (22 of them; 87 specs in all, with the 3 statements which only Enterprise Developer has: `ALLOCATE CURSOR`, `ASSOCIATE LOCATORS`, and format 2 of `CALL`).

Checked on 2026-12-19:

- Enterprise Developer 2.2 update 1 and update 2 draw every diagram as 2.2 (their pages differ in the HTML header, the language of the text and the quotes of examples).
- `PERSIST` (BKDBDBESQLS027): Enterprise Developer 2.1 to 2.3 give it as a line after "The syntax is:", `PERSIST cursor_name TO xml_destination`, the statement of 3.0 without `AT`; its spec is now `BKDBDBESQLS027a@2.1-3.0`.
- Where pages name a host variable `:row_count` and others `:host_integer` (HRDBRHESQL0F, 0G, 0H, 10), or draw a line one character longer (HRDBRHESQL11), the syntax is the same and the spec is one.

How the versions differ:

- Before 4.0 most statements have no `AT`.
- 2.1 to 2.3 have only `QUERYTIME`, `LOGINTIME`, `APPLICATION` and `HOST` in `SET OPTION`, `FETCH` without indicator variables and `ROLLBACK` without `TO SAVEPOINT`.
- `SET TRACELEVEL` goes up to 4 until 6.0.
- `GET DIAGNOSTICS` of 2.2 and 2.3 has fewer items.
- 2.1 to 2.3 name `:host_integer` `:row_count`, the same syntax.
- The English pages of Visual COBOL 3.0 and 11.0 have no `DATASET`, which the Japanese ones have.

All versions are one level, as nothing tells strict mode the version of OpenESQL: it takes what any of them draws, and reports what needs what native code does not have:

- `EXEC ADO` of 2.1 to 2.3 and of the English pages of Enterprise Developer 7.0 and 8.0 (`BIND`, `GET` and `UNBIND CONNECTION`), which is ADO.NET (GUID-85E9CEC5 of Enterprise Developer 7.0);
- `WITH RETURN` of `DECLARE CURSOR` and `CLOSE`, only in SQL CLR stored procedures, .NET programs (HRDBRHESQL08 and HRDBRHESQL05 of the English pages of Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0).

Several queries in one `DECLARE CURSOR`, each followed by `;`, are taken, with a result set for each (the tests
`cursor_of_several_queries_of_open_esql` and `other_precompilers_in_open_esql`).

- They are native OpenESQL, not SQL CLR only. Visual COBOL 11.0 has them for standard OpenESQL programs too:
  - the text of HRDBRHESQL08 (DECLARE CURSOR);
  - the example of GUID-F76DC9CA (OpenESQL カーソルおよび結果セットの操作).
- The diagram draws them only in the English pages of Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0.
- The `;` after the last query may be left out. The example of GUID-F76DC9CA has it.
- `FETCH` reads the first result set; `GET NEXT RESULT SET` makes the next one available.
- The queries are one statement of the description. The answer of its `OPEN` has the later result sets in
  `result-sets`.
- Without `sql = "openesql"` they are refused, as being of OpenESQL.

### Statements of other precompilers

The statements of other precompilers are reported as well (the test `other_precompilers_in_open_esql`).

- Taken only with the directive PROCOB: `VAR`, blocks of PL/SQL, `RETURNING` in `INSERT`, `UPDATE` and `DELETE`, host variables without a colon in `FETCH` and `SELECT INTO`, and `CALL function_name (...) INTO :result_hvar` (format 2 of CALL in Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0, "the Pro*COBOL syntax for calling database functions"). PROCOB needs `DBMAN=ADO` and applies to .NET applications only (GUID-3492935C of Enterprise Developer 7.0, the same in 8.0 to 10.0 and Visual COBOL 12.0); the directives of Visual COBOL 11.0 (HRDBRHSQLO03) have no PROCOB.
- `ALLOCATE CURSOR` and `ASSOCIATE LOCATORS` (GUID-9AF327F1 and GUID-CD58633C of Enterprise Developer 11.0) are for clients of SQL CLR stored procedures compiled with `DBMAN=ODBC` and `DIALECT=MAINFRAME`, an option which Visual COBOL 11.0 does not have.
- `DECLARE TABLE` is taken in working-storage, where MDCLGEN writes it, and reported in the procedure division (COBES0115, HRDBRHSQLE0O).
- `SELECT` outside the procedure division is reported (COBES0114, HRDBRHSQLE0N).
- No page has `TYPE`, `ARRAYLEN`, `CONTEXT`, `ENABLE THREADS`, `ALLOCATE` and `FREE` of a host variable, `ALLOCATE`, `DEALLOCATE`, `GET` and `SET DESCRIPTOR`, or the LOB statements, and they are reported so.

Searched for them: every page of Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.3 to 12.0 in `reference/micro-focus`, in Japanese and English, and of Net Express and Server Express; among them 埋め込み SQL 文 (HRDBRHESQL25), EXEC SQL 文 (GUID-442862E5), the keywords (HRDBRHESQL14), the directives (HRDBRHSQLO03 and the pages after it) and the messages of the preprocessor (COBES). The result:

- Only the pages of PROCOB name `EXEC SQL VAR`.
- `SQL-CURSOR` is only a reserved word (HRLHLHARES04).
- `LOCK TABLE` is in the SQL reference of XDB (HRQRRHSQLX3N), not in OpenESQL.
