# OpenESQL

English · [简体中文](../../zh/using/input/openesql.md) · [日本語](../../ja/using/input/openesql.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

With `sql = "openesql"` (`--sql openesql`) the statements of OpenESQL, the precompiler of Micro Focus, are executed as well. So they are with the directive `SQL` in the source, as `DBMAN=ODBC` is its default (HRDBRHSQLO0H of Visual COBOL 11.0); the built-in `SQLCA` still needs `sql = "openesql"`.

## Options which change what statements give

- `CHECKSINGLETON`, `NOCHECKSINGLETON` and `ANSI92ENTRY` (below).
- `CLOSE_ON_COMMIT=NO` and `CLOSE_ON_ROLLBACK=NO` keep the cursors open after `COMMIT` and `ROLLBACK` (GUID-A6D23CA1, GUID-773F494B), but `ANSI92ENTRY` closes those which are not `WITH HOLD` (HRDBRHSQLO05).
- `OPEN` of a cursor which is open closes it and opens it again, and with `CHECKDUPCURSOR` gives -19516 and `24000`, and with `ANSI92ENTRY` -19516 and `07005`, without asking the description ([Errors of cursors, NULL and EXECUTE IMMEDIATE](#errors-of-cursors-null-and-execute-immediate)).
- A `PIC X` host variable is sent up to its first NUL, and with `ALLOWNULLCHAR` whole (HRDBRHSQLO04).
- With `CURSORCASE` the names of cursors are told apart by case, as they are written, and without it they are not (HRDBRHSQLO0F).
- `BEHAVIOR` chooses whether a cursor which is not declared `SCROLL`, `KEYSET`, `DYNAMIC`, `STATIC` or `FORWARD` scrolls: with `OPTIMIZED` and `MAINFRAME`, the default, it is read only unless it is `FOR UPDATE`, with `ANSI` updatable unless it is `FOR READ ONLY` (or `READ ONLY` in `DECLARE`); a read only one only goes forward, while an updatable one is `KEYSET` or `DYNAMIC` and scrolls (HRDBRHSQLO08, GUID-F656FCDD, GUID-0B03FC41).
- After `BEHAVIOR` and `TARGETDB` its primitive directives `DEF_CURSOR`, `RO_CURSOR` and `UPD_CURSOR` change that, and those for prefetching, concurrency and isolation change nothing here; one before them is refused, as it only works after them (RHDBRHSQLO09F008).
- `BEHAVIOR=UNOPTIMIZED` brings back what earlier products did: a cursor which is not declared read only scrolls and is updatable, and the cursors stay open after `COMMIT` and `ROLLBACK`, whatever `CLOSE_ON_COMMIT` and `CLOSE_ON_ROLLBACK` say. Refused with it:
  - a `FETCH` which scrolls a cursor `FOR READ ONLY`, as no page tells whether it scrolls;
  - the primitive directives, as the tables of `BEHAVIOR` have no column for `UNOPTIMIZED`;
  - `ANSI92ENTRY`, which closes the cursors at the end of a transaction, as no page tells which of the two wins;
  - `SET SCROLLOPTION`, which only then chooses at run time whether the cursors declared after it scroll (HRDBRHESQL0Y), and `SET CONCURRENCY READONLY`, which then makes them read only (HRDBRHESQL0V).
  - That these cursors scroll follows the default `DYNAMIC` of `SET SCROLLOPTION`; HRDBRHESQL0Y adds that it is `FORWARD` when the ODBC driver has no `DYNAMIC`, and HRDBRHESQL0V that the concurrency is `READONLY` when it has no `LOCKCC`. With a description there is no driver, so a program that counts on such a driver is not one this runs as it would.
  - Pages: HRDBRHSQLO08, GUID-643BE97C and GUID-F83D3B45 (Enterprise Developer 2.3), GUID-A6D23CA1, GUID-773F494B, HRDBRHSQLO05.
- `AUTOCOMMIT`, `TRANSACTION=AUTO` and `ESQLVERSION=2.0` commit each statement after it; `ESQLVERSION=2.0` also sets `CURSORCASE`. Whether that commit closes the cursors which are open no page tells, so a `FETCH` of one then needs an answer of its own, as after `COMMIT`.
  - `SET AUTOCOMMIT OFF` and `ON` override the directive for the connection; `BEGIN TRANSACTION` starts a transaction in autocommit mode, which the next `COMMIT` or `ROLLBACK` ends.
  - Each connection follows its own mode: `CONNECT` starts one with the mode of the directives, `SET CONNECTION` and `AT` choose it, `DISCONNECT` and `CONNECT RESET` end it. A connection named by a host variable is not followed, so `CONNECT`, `SET CONNECTION` and `DISCONNECT` with one are refused once a connection has its own mode, and `SET AUTOCOMMIT` and `BEGIN TRANSACTION` are refused after one chose the current connection.
  - `ESQLVERSION` with another value after `2.0` is refused, as the page tells what each value sets but not whether a later one takes back `AUTOCOMMIT` and `CURSORCASE`.
  - Other statements are executed as without it.
  - Pages: HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K.

## Options which change nothing here

- `DBMAN=ODBC`, `NOAUTOCOMMIT`, `STMTCACHE`, `PREFETCH`, `CONNECTIONPOOL`, `THREAD` (there is one thread), and the traces (`CTRACE`, `HSFTRACE`, `ODBCTRACE`, `TRACELEVEL`).
- What is only for compiling: `CHECK`, `FIPSFLAG`, `DB`, `PASS`, and `USER-SQLDA`, which only keeps the precompiler from taking an SQLDA for a host variable (GUID-80529280).
- `PICXBINDING`, as it only changes the spaces at the end of what a `PIC X` host variable sends, or sends an empty text for one of only spaces, which the answers do not tell apart (that Oracle keeps that as NULL is what the database does); but with `ALLOWNULLCHAR` only `PICXBINDING=DEFAULT` is taken (GUID-B62C5427). With a database through ODBC it changes what is sent: see [What runs through ODBC](#what-runs-through-odbc).
- `TARGETDB`, which in what a program gets only keeps or removes a `FOR READ ONLY` which OpenESQL adds itself (HRDBRHSQLO12). It also decides which other options are taken: `BEHAVIOR` needs `DB2` or `ORACLE` before it, and `ORACLE` excludes `UPD_CURSOR=DYNAMIC` (refused below); `MSSQLSERVER`, `PGSQL` and `PGSQLAWS` are refused.
- `DECDEL`, the decimal point of the text of a number for ODBC, as the answers compare numbers by value (HRDBRHSQLO0I).
- `ARRAYCHECK` and `NOARRAYCHECK`, which only decide whether the precompiler reports COBES0125 and COBES0112, which it may give wrongly for an indicator table with a host variable which is not a table (GUID-3970CF2B, GUID-5C18BD3D, HRDBRHSQLE0L); a group then gets the indicators in order, as BKDBDBEDB2S011 has it.

## Options which are refused

- `DBMAN=JDBC`, as it is for JVM COBOL.
- `NIST`, as its page tells only that it keeps to the NIST interpretation of ANSI 92 entry level (HRDBRHSQLO0R; so does Server Express 4.0 SP2, and a search found no more in the pages of Visual COBOL 2.3 to 5.0).
- `TARGETDB=MSSQLSERVER`, as `AUTOFETCH` is on then with `BEHAVIOR=OPTIMIZED`, the default, and its page tells that an error of `OPEN` is put off to the next `FETCH`, once only on UNIX and once without that (HRDBRHSQLO07).
- `BEHAVIOR` without `TARGETDB` of `DB2`, `ORACLE` or `MSSQLSERVER` before it, which is an error (COBES0201, GUID-34A47026).
- `UPD_CURSOR=DYNAMIC` with `TARGETDB=ORACLE`, in either order, which is an error (COBES0208, GUID-BE5DA735).
- `TARGETDB=PGSQL` and `TARGETDB=PGSQLAWS`, which Visual COBOL 12.0 adds (qqt1742952490982), as the rules here follow 11.0, which does not have them.
- `ODBCV3`, as its page tells that SQLCODE and SQLSTATE may differ but not which, while OpenESQL itself gives `02000`, `21000` and `24000`, and the page of `ANSI92ENTRY` has `ODBCV3` change one `24000` to `07005` (HRDBRHSQLO0U, HRDBRHSQLO05).

The other options are after `ERRORMAP` below.

## Answers

Their answers are those of the table above:

| Statement | What it needs |
| --- | --- |
| `BEGIN TRAN`, `SYNCPOINT`, `RESET CONNECTION`, `BIND CONNECTION`, `SET AUTOCOMMIT`, `SET SCROLLOPTION` and the other settings | `sqlcode`, or what `other-sql` says |
| `SET :H = CURRENT CONNECTION`, `GET HDBC INTO :H`, `CONNECT ... RETURNING :H`, `INTO :H DELETE ... OUTPUT ...` | `rows` with one row |
| `:R = CALL P(...)` | as `CALL ... INTO`: `rows` with one row, and `sets` for its parameters |
| `EXECSP P :A OUTPUT` | as `CALL`: `sqlcode`, and `sets` |
| `OPEN` of a cursor of `CALL`, `EXECSP`, `QUERY ODBC` or `INSERT ... OUTPUT` | `rows`, with that statement as `statement` |
| `CLOSE` of a cursor of `:R = CALL P(:A OUT)` or `EXECSP` | `sets` with the parameters which come back and the result (`R`), which `CLOSE` gives (OPEN, HRDBRHESQL0L); `OPEN` does not read `R` |
| `EXECUTE` of a prepared `{call P(?, ? out)}`, `CLOSE` of a cursor of one | `sqlcode`, and `sets` for the host variables of `USING` which get a value: those of a marker with `OUT`, `OUTPUT` or `INOUT`, and the result of `{? = call F(?)}` (cdz1742952471651). `EXECUTE` needs an answer then, as `other-sql` does not tell what comes back; a call which only sends does not |
| A call with one item for two parameters, `CALL P(:N:IA, :N:IB OUT)` | `sets` for `N`: it means the parameter with `OUT`, `OUTPUT` or `INOUT`, and sets its indicator. Where two of them come back the run stops, as the answer does not tell which one it means: use a host variable for each. Where none of them comes back (no word, `IN` or `INPUT` on all its uses) the run stops too, as no parameter gives a value back: give it `OUT`, `INOUT` or `OUTPUT`, or leave `sets` out. `with` for `N` is the value which is sent; where it is sent twice with values which differ, such as NULL by one of its indicators, or where two `FILLER` of a group do, the run stops too: use an item with a name of its own for each |
| A call with a group, `CALL P(:G:IND, :N OUT)` | `with` and `sets` for its items, `"G.GA"` |
| `GET NEXT RESULT SET FOR C` | nothing: the result sets after the first one are in `result-sets` of the answer of `OPEN` |
| `INIT` of the SQL directive | the answer of `CONNECT USING 'DSN=...;UID=...;PWD=...'`, made of `DB` and `PASS` (ibk1742952485065) |
| `FOR :N CALL P(:A, :B)` with tables | one answer, as `INSERT` with tables: `with` gives the elements (`"A(1)"`), and `sets` elements of the rows which it is for |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

A stored procedure can give several result sets (GUID-B5756FC8, BKDBDBESQLS017):

- `rows` has the first, and `result-sets = [[["C"]], []]` those after it, each a list of rows.
- After the last row of one, `FETCH` gives 100 until `GET NEXT RESULT SET` makes the next one available, with 0; when there is none it gives 100 and `02000`.
- `AT` before it is refused, as the page tells only that without it the statement is at the database of the cursor.

A cursor of several queries, each followed by `;`, gives a result set for each (GUID-F76DC9CA). Its `statement` is the
whole text of the queries, as `"SELECT A FROM T; SELECT B FROM U;"`; the answer of its `OPEN` has the first result
set in `rows`, and the others in `result-sets`.

## DESCRIBE CURSOR

`DESCRIBE CURSOR C1 INTO :SQLDA` puts the columns of the result set of an open cursor into the SQLDA (elf1742952514882 of Enterprise Developer 12.0). With the answers of a description the columns are in an answer with `columns` for the query of the cursor, as for `DESCRIBE` of a statement:

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
rows = [["ANN", 1.5], ["BOB", 2]]

[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
columns = [
  { name = "NAME", type = 452, length = 5, ccsid = 1208 },
  { name = "PRICE", type = 485, length = [7, 2] },
]
```

- `OPEN` takes the answer with `rows` and `DESCRIBE CURSOR` the one with `columns`. An answer is for one statement; `repeat = true` makes it for more, also for `DESCRIBE S1` and `DESCRIBE CURSOR C1` of one text.
- A cursor declared `AT DB1` has `AT DB1` before the query, as in the answer for `OPEN`.
- The text of a prepared statement is the one at `OPEN`, also after another `PREPARE` of the name.
- After `GET NEXT RESULT SET` the columns of the query are not taken, as they are those of the first result set. Give the statement an answer of its own: `statement = "DESCRIBE CURSOR C1 INTO :SQLDA"`.
- A cursor which is not open for certain stops the run, with `ANSI92ENTRY` too: the page describes "the name of an open cursor" and gives no SQLCODE for another. So does one which `COMMIT`, the commit of autocommit mode, or the end of its connection closed or may have closed. An answer for the statement itself gives it.
- After the last connection ended it gets -19701.
- Refused before the program runs: `AT` before the statement, which its syntax does not have, and a cursor without a `DECLARE`.

**Who is affected**: programs with `DESCRIBE CURSOR`, which are refused as a whole without it. They run, and need the answer with `columns`.

Tests: `describe_cursor_of_open_esql_elf1742952514882`, `answers_for_describe_cursor_elf1742952514882_qez1742952484255`, `describe_cursor_which_is_not_open_elf1742952514882_pih1742952490398_iij1742952484981`, `describe_cursor_example_of_the_guide_elf1742952514882`; compiled: `sql-describe-cursor-mf.cbl`. Through a database see [below](#a-database-through-odbc).

<a id="sqlda-order-of-bytes"></a>

## The order of bytes behind an SQLDA

With little-endian rules (Micro Focus, GnuCOBOL) `FETCH`, `OPEN` and `EXECUTE` with an SQLDA take each integer at SQLDATA and each indicator at SQLIND as a COMP-5 item. A COMP item there needs a flag in SQLTYPE:

| Item | SQLTYPE for OpenESQL (cck1742952470485 of Visual COBOL 12.0) | SQLTYPE for Db2 (`db2a0180.htm`, `db2a0179.htm` of the Db2 7 Application Development Guide) |
| --- | --- | --- |
| COMP-5 at SQLDATA | 500, 496 or 492, as `DESCRIBE` writes it | The same |
| COMP, COMP-4, BINARY or COMP-X at SQLDATA | The same + 8192 | None: declare it COMP-5 |
| COMP-5 at SQLIND | Odd | Odd |
| COMP at SQLIND | Odd + 4096 | None: declare it COMP-5 |
| Length at level 49, SQLTYPE 448 or 456 (449 or 457 with an indicator) | COMP-5 from Server Express 2.0 on, with no flag; COMP with + 8192 in a release which settles it | COMP-5 (Table 33) |

- With big-endian rules, those of the IBM mainframe, COMP and COMP-5 are one. OpenESQL takes the flags there too, and they change nothing.
- The precompiler decides, not the dialect: `sql = "openesql"` or `sql = "db2"`.
- The length of SQLTYPE 448, 449, 456 and 457 of OpenESQL is COMP-5 from Server Express 2.0 on (to 12.0; `MF` alone is 12.0). Before Server Express 2.0 (`--dialect MF:COBOL-3.2`, `MF:OC-4.1`, `MF:LEVEL-10`, `MF:NE-3.0`, `MF:NE-3.1` and earlier levels), with rules without a release of Micro Focus (`--dialect GC`), and with 8192 in every release, it is the point `USQ143`.
- SQLTYPE 454 and 455 are fixed-length character items, as 452 and 453 are: the tables of Server Express 2.2 and of Server Express 4.0 SP2 give them, also for Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0, and the constants of 3.0 to 12.0 name 454. Server Express 2.0 and 2.0.11 SP1, Net Express 5.1, Enterprise Developer 2.1 to 2.3 and 3.0 and later have 452 and 453.
- Java has the same rules with the answers of a description.

A program whose SQLDA is for another item gets the number with its bytes swapped, and a warning. This one shows 1792, not 7:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPNO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 EMP-NO PIC S9(4) COMP.
       01 SHOWN PIC ZZZZ9.
       01 SQLDA.
          05 SQLDAID PIC X(8).
          05 SQLDABC PIC S9(9) COMP-5.
          05 SQLN PIC S9(4) COMP-5 VALUE 1.
          05 SQLD PIC S9(4) COMP-5 VALUE 1.
          05 SQLVAR OCCURS 1.
             10 SQLTYPE PIC S9(4) COMP-5.
             10 SQLLEN PIC S9(4) COMP-5.
             10 SQLDATA POINTER.
             10 SQLIND POINTER.
             10 SQLNAME.
                49 SQLNAMEL PIC S9(4) COMP-5 VALUE 0.
                49 SQLNAMEC PIC X(30).
       PROCEDURE DIVISION.
           MOVE 500 TO SQLTYPE(1).
           MOVE 2 TO SQLLEN(1).
           SET SQLDATA(1) TO ADDRESS OF EMP-NO.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT NO FROM EMP END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 USING DESCRIPTOR :SQLDA END-EXEC.
           MOVE EMP-NO TO SHOWN.
           DISPLAY SHOWN.
           STOP RUN.
```

With these answers in `answers.toml`:

```toml
format = 1

[[sql]]
statement = "SELECT NO FROM EMP"
rows = [[7]]
```

```sh
cobaltite run --dialect MF --sql openesql --input answers.toml EMPNO.cbl
```

```text
SQLVAR(1) is at EMP-NO, which is COMP, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare EMP-NO COMP-5 (cck1742952470485 of Visual COBOL 12.0)
```

Behind `MOVE 500 TO SQLTYPE(1)` this line makes it right, and so does `EMP-NO PIC S9(4) COMP-5`:

```cobol
           ADD 8192 TO SQLTYPE(1).
```

**Who is affected**, with little-endian rules:

| A program which | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| has OpenESQL and a COMP, COMP-4, BINARY or COMP-X item at SQLDATA with SQLTYPE 500, 496 or 492 | The number | The bytes swapped, 1792 for 7, with a warning | Add 8192 to SQLTYPE, or declare the item COMP-5 |
| has Db2 and such an item, or a COMP length with SQLTYPE 448 or 456 | The number or the text | The bytes swapped, with a warning; a length which is too long then is refused | Declare the item, or the length, COMP-5 |
| has OpenESQL or Db2 and sends a COMP indicator whose value has another sign with its bytes swapped, such as 200 | The value | NULL, with a warning; for -2767 a value and not NULL | OpenESQL: add 4096 to SQLTYPE. Db2 and OpenESQL: declare the indicator COMP-5, or have only 0 and -1 in it |
| does one of these by an address which a program without an SQLDA took, or for an item behind an `OCCURS DEPENDING ON` | The number, or the value | The bytes swapped, and NULL for an indicator such as 200, **without a warning** | The same. Look at each place which sets SQLDATA or SQLIND |
| has OpenESQL or Db2 and a COMP-5 item, or sends a COMP-5 indicator such as 200 | The bytes swapped, or NULL | The number, or the value | Nothing |
| has OpenESQL of Server Express 2.0 or later (to 12.0; `MF` alone is 12.0), and SQLTYPE 448, 449, 456 or 457, also from `DESCRIBE` | Right with a COMP length, wrong or refused with COMP-5 | Right with COMP-5; with COMP the bytes swapped, with a warning, and a length too long is refused | Declare the length COMP-5 |
| has OpenESQL of a release before Server Express 2.0 (Micro Focus COBOL 3.2, the levels before Object COBOL 4.1, Object COBOL 4.1, Net Express 3.0 and 3.1), or rules without a release of Micro Focus as `--dialect GC`, and SQLTYPE 448, 449, 456 or 457, also from `DESCRIBE` | Right with a COMP length, wrong or refused with COMP-5 | Refused, `USQ143` | Set SQLTYPE to 452 (453 with an indicator) and describe a `PIC X` item, ours there by Table 33 of the Db2 7 Application Development Guide, or `--unspecified USQ143=unguaranteed`, with 8192 for a COMP length |
| has OpenESQL from Server Express 2.0 on and 8192 with SQLTYPE 448, 449, 456 or 457 | Refused, `not supported: SQLTYPE` | Refused, `USQ143` | Take 8192 away and declare the length COMP-5, or set SQLTYPE to 452 (453 with an indicator) and describe a `PIC X` item, 454 (455) in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 |
| has no precompiler, and SQLTYPE 500, 496, 492, 448, 449, 456 or 457 | Right with COMP; swapped with COMP-5 | Refused, `USQ142` | Name the precompiler: `sql = "openesql"` or `"db2"` for SQLTYPE 500, 496 and 492, and `sql = "db2"` for a length, as with `openesql` the length is COMP-5 only from Server Express 2.0 on and `USQ143` before that and with 8192; describe a COMP-3 item with SQLTYPE 484, or a `PIC X` item with the fixed-length character code of the release's SQLTYPE table (452, or 453 with an indicator; 454, or 455 with an indicator, in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0; 452/453 for Db2 and without a release of Micro Focus); or `--unspecified USQ142=unguaranteed` for COMP-5 items |
| has no precompiler, and sends an indicator such as 200 | The value with COMP, NULL with COMP-5 | Refused, `USQ142` | Name the precompiler, or `MOVE 0` to the indicator |
| has HiRDB, and one of the last two | As in the last two rows | Refused, `USQ142` | Name the host variables in `USING` or `INTO` instead of the SQLDA, as in `FETCH C1 INTO :X` |
| has a rule file which does not tell the order of the bytes | Big-endian | Refused before the run | Set `byte-order` in the rule file |

- The warning comes once for each item at an SQLVAR, with how often, whatever the values are; also if another program filled the SQLDA or the pointer was moved within the record. There is none where the program describes the same storage in the other order too, by a `REDEFINES`, another record of the file or another record of the `LINKAGE SECTION`, as nothing is certain then. If only another program describes it so, as the argument of a parameter, look at both before you follow the warning.
- `USQ142` and `USQ143` refuse a `FETCH` before it takes a row. `OPEN` and `EXECUTE` run with a number whose bytes are the same in both orders, such as 0 and -1, and with NULL. A parameter of a prepared call which comes back (`OUT`, `INOUT`) is refused as in a `FETCH`, whatever it holds.
- HiRDB has data codes of its own in its SQLDA (UAP Development Guide, 8.2.11 and Appendix B.1), which is not executed yet. The values of SQLTYPE here are those of Db2; its message says only to name the host variables in `USING` or `INTO`.
- A `FETCH` puts only 0 and -1 into an indicator, which are the same in both orders.
- Tests: `order_of_bytes_behind_an_sqlda`, `example_of_the_guide` (`apps/cobaltite-cli/tests/openesql_sqlda.rs`).

## Host variables with a subscript

A host variable, or its indicator, with a subscript or a part of an item, `:QTY(2)`, `:QTY-ONE:QTY-IND(2)` or `:NAME(1:2)`, is refused before the program runs, interpreted, compiled and in Java. "Subscripting is not allowed in SQL statements" (iwu1742952492283 of Visual COBOL 12.0), and the compiler has the error COBES0124 for it (njz1743377762425 of 10.0). So it is for Db2: "Do not use ... reference modification, and subscripts within SQL statements" (Application Programming and SQL Guide 12, SC27-8845-02, p. 290). And for NetCOBOL: "A host variable cannot be reference modified or subscripted in an SQL statement" (V11.1 Language Reference, B1WD-3304-05ENZ0, 8.3.5).

- The message is `not allowed: EXECUTE S1 USING :QTY(2), as the host variable :QTY(2) has a subscript or is a part of an item, and in OpenESQL "subscripting is not allowed in SQL statements" …; MOVE it to or from an item without OCCURS, and use that`.
- A table without a subscript is all of its elements, and a group can have a table of indicators, `:G:QTY-IND`. `CALL :NAME (:N)` has no subscript.
- A group in a `CALL` or `EXECSP` is its items in turn, each with its element of the indicators and with `OUT` or `INOUT` of the group (iwu1742952492283). For a parameter with its name, `K = :G`, and for the result, `:G = CALL F(:N)`, a group of several items is refused before the program runs: write its items.
- The parameters of `CALL` and `EXECSP` can stand in parentheses or without them (dbesql.htm of Net Express 5.1): `EXECSP P (:A, :B OUT)` and `CALL P :A, :B OUT`. A call in dynamic SQL, `{CALL P (?)}`, needs them (cdz1742952471651), and so does a `CALL` with a host variable and without parentheses with Db2, HiRDB, Pro\*COBOL and without a precompiler: a `CALL` without a host variable, such as `CALL P 5` or `CALL P CURSOR`, is sent to the database as written (OES-101).
- Behind a parameter of `CALL` and `EXECSP` stands `IN`, `INPUT`, `INOUT`, `OUT` or `OUTPUT`; without a word it is only sent (iaq1742951816041; dbesql.htm of Net Express 5.1, which has them for both statements; the page of `EXECSP`, gmc1742952483983, has only `OUT` and `OUTPUT`). `CALL` and prepared calls also have `CURSOR`, for Oracle (cdz1742952471651). Any other word, or a second one, is refused: in a static call before the program runs, in a prepared one at `EXECUTE` or `OPEN`, through ODBC at `PREPARE`.

```cobol
MOVE QTY(I) TO QTY-ONE.
MOVE QTY-IND(I) TO IND-ONE.
EXEC SQL EXECUTE S1 USING :QTY-ONE:IND-ONE END-EXEC.
```

**Who is affected**: programs of OpenESQL, Db2, HiRDB and NetCOBOL with such a host variable. In `VALUES`, `WHERE`, `SET`, `USING` and `CALL` they ran with the whole table in place of the element, and with the first indicator in place of the one named. Programs with the answers of a description whose `{call P(? out)}` had only `other-sql` stop at `EXECUTE`, and need an answer with `sets`: the host variable kept its old value. A static `CALL P(:N:IA, :N:IB OUT)` whose answer sets `N` set the indicator `IA` of the first parameter; it sets `IB`. Programs with a group of several items in `K = :G` or `:G = CALL F(...)` ran and are refused. An answer whose `with` names an item which is sent twice with values which differ was compared with the first use, and stops: use an item with a name of its own for each. An answer whose `sets` names an item where no parameter of the call comes back (no word, `IN` or `INPUT` on all its uses) set the first use and stops with `not supported: an answer which sets <item>, as no parameter of the call gives a value back`: give the parameter `OUT`, `INOUT` or `OUTPUT`, or leave `sets` out. `EXECSP P :N INOUT, :M` was not understood and runs. `CALL P(:N FOO)` ran as if `FOO` were not there, and is refused: correct the word, or leave it out. So is a condition or a time zone behind a host variable, `CALL P(:N IS NULL)` or `CALL P(:N AT TIME ZONE 'UTC')`, as a parameter is a host variable or a literal: put the value into an item before the call.

Tests: `answers_for_one_item_twice_in_a_static_call_iaq1742951816041_gmc1742952483983`, `no_subscript_of_a_host_variable_iwu1742952492283_njz1743377762425`, `guide_of_an_element_of_a_table_in_open_esql_iwu1742952492283`, `a_subscript_in_sql_is_refused_iwu1742952492283`, `answers_for_calls_in_dynamic_sql_cdz1742952471651_hrdbrhesql0l`, `answers_for_a_group_in_a_static_call_iwu1742952492283_iaq1742951816041_gmc1742952483983`, `a_group_for_one_parameter_with_a_name_or_the_result_is_refused_iwu1742952492283_iaq1742951816041`, `with_for_one_item_of_two_uses_hrdbrhesql0l_iaq1742951816041`, `cursor_of_a_call_of_a_procedure_named_by_a_host_variable_iaq1742951816041`, `a_group_in_every_statement_through_odbc_iwu1742952492283_iaq1742951816041`, `with_for_two_filler_of_a_group_iwu1742952492283`, `answers_for_tables_in_a_group_and_a_table_of_groups_iwu1742952492283_iaq1742951816041`, `every_word_behind_a_parameter_dbesql_iaq1742951816041_cdz1742952471651`, `another_word_behind_a_parameter_is_refused_dbesql_cdz1742952471651`.

## Connections, cursors and other-sql

With the answers of a description a connection which ends takes its cursors with it, and a statement which cannot succeed gets no 0 from `other-sql` (Visual COBOL and Enterprise Developer 12.0).

| Statement | Cursors which it closes |
| --- | --- |
| `DISCONNECT` (iij1742952484981), `CONNECT RESET` (bcj1764777205979), `COMMIT` and `ROLLBACK` with `RELEASE` (vky1742952484548) | All of that connection, also those `WITH HOLD` |
| `RESET CONNECTION` (epa1742952516327) | All |
| `SYNCPOINT` (zzu1742952517334) | All but those `WITH HOLD` |
| `COMMIT` and `ROLLBACK`, with or without `AT` | Those of that connection, by the options above. `AT` with the name of the current connection is that connection |

- `FETCH` of such a cursor stops the run while another connection is left, as the pages tell what it gives only with `ANSI92ENTRY` (-19519, see the next section): the message is "DISCONNECT closed the cursor C1, or may have ...". An answer for the `FETCH` gives it.
- `CLOSE` of such a cursor stops the run as well: a cursor "must be declared and opened before it can be closed" (upl1742952514415), and no page tells what it gives else. An answer for the `CLOSE` gives it.
- `OPEN` of such a cursor opens it, also with `CHECKDUPCURSOR` (ssm1742952490517).
- After the last connection ended, a statement gets -19701, and `DISCONNECT` and `CONNECT RESET` get -19702, until the next `CONNECT`. `SET CONNECTION` makes no connection.
  - An answer with `sqlcode` for the statement decides, and so does an `other-sql` with an error. An answer with only `rows` does not: it is what the database gives, which needs a connection.
  - `SQLSTATE` after it is refused without such an answer, and `SQLERRMC` is the point `USQ059`.
- A name of no connection, as it ended or no `CONNECT` made it: `SET CONNECTION` and a statement `AT` that name are the point `USQ072`, refused by default and -19701 at `unguaranteed`; `DISCONNECT` and `CONNECT RESET` of it get -19702.
- After the current connection ended while another one is left, no page says which one is current (iij1742952484981): a statement without `AT` is the point `USQ130`, which is always refused. `SET CONNECTION` chooses one.
- A statement prepared before its connection ended has to be prepared again: `EXECUTE` of it, or `OPEN` of a cursor for it, is the point `USQ131`, which is always refused.
- The value of a host variable names the connection as a name in the text does. A statement which succeeds before any `CONNECT` counts as a connection made elsewhere.
- What dynamic SQL cannot have is the point `USQ064` with `other-sql` as it is through ODBC: `SELECT INTO`, a host variable or a comment in the text of `PREPARE`, `SELECT INTO`, a host variable or a parameter marker in that of `EXECUTE IMMEDIATE`, and `EXECUTE` with another number of host variables than parameter markers. It is refused by default; at `unguaranteed` the statement gets what `other-sql` says.

**Who is affected**: programs of OpenESQL which run with the answers of a description, interpreted, compiled or in Java.

| The program | Without this rule | Result | What to do |
| --- | --- | --- | --- |
| Reads a cursor on after one of the statements of the table | The next row, SQLCODE 0 | The run stops, or -19701 | Correct the program, or give the `FETCH` an answer |
| Opens a cursor again after one, with `CHECKDUPCURSOR` | -19516 | 0 | Nothing |
| Executes statements after the last `DISCONNECT` | What `other-sql` or the `rows` of its answer say | -19701 or -19702 | Correct the program, or give the statement an answer with `sqlcode` |
| Goes on without `SET CONNECTION` after `DISCONNECT` of the current one of two connections | What `other-sql` or the `rows` say | The run stops with `USQ130` | Add `SET CONNECTION` or `AT` |
| Uses the name of a connection which ended | What `other-sql` says | The run stops with `USQ072`, or -19702 | Correct the name, or connect again |
| Closes a cursor after one of the statements of the table | 0 | The run stops, or -19701 | Close it before, or give the `CLOSE` an answer |
| Executes after `DISCONNECT` and `CONNECT` what it prepared before | What `other-sql` says | The run stops with `USQ131` | Prepare it again |
| Prepares or executes what dynamic SQL cannot have | What `other-sql` says | The run stops with `USQ064` | Correct the program, or give the statement an answer |

With this answer a `FETCH` after `DISCONNECT` gets -501:

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

Tests: `cursors_closed_with_their_connection_iij1742952484981_vky1742952484548_epa1742952516327_zzu1742952517334`, `cursor_of_a_connection_which_another_program_ends_iij1742952484981`, `checkdupcursor_after_a_statement_which_closed_the_cursor_ssm1742952490517`, `statements_after_the_last_connection_ended_iij1742952484981`, `dynamic_sql_with_other_sql_usq064`; compiled: `sql-connections-mf.cbl`.

## Errors of cursors, NULL and EXECUTE IMMEDIATE

What the pages of Visual COBOL and Enterprise Developer 12.0 give for these statements, with the answers of a description and through ODBC. An answer of its own for the statement decides.

| Statement | Without `ANSI92ENTRY` | With `ANSI92ENTRY` |
| --- | --- | --- |
| `OPEN` of a cursor which is open | It is closed and opened again; with `CHECKDUPCURSOR` -19516 and `24000` (ssm1742952490517) | -19516 and `07005` (pih1742952490398) |
| `FETCH` of a cursor which is not open | The run stops and asks for an answer, as no page tells what it gives | -19519 and `24000` |
| `FETCH` of a NULL for a host variable without an indicator (wyi1742952484157) | 0, `22002` and `SQLWARN2`; the other columns and rows are put | -19425, `22002` and `SQLWARN2`; the columns before it stay, and no further ones are put |
| `EXECUTE IMMEDIATE` of a statement which returns rows (ezh1742952515167) | +1, and the rows are discarded | The same |

- The page of `ANSI92ENTRY` gives only the SQLSTATE of a `FETCH` of a cursor which is not open. The -19519 is from the default SQLCODE mappings, which have it for -501 of Db2, "the cursor identified in a FETCH or CLOSE statement is not open" (rbd1742951809525; Db2 12 for z/OS, SC27-8845-02).
- A cursor is not open before its `OPEN`, after `CLOSE`, and after a statement which closed it for certain. After autocommit mode that is not certain: the `FETCH` needs an answer.
- A second `OPEN` which fails leaves the cursor closed, as `OPEN` closes it first (ssm1742952490517). `FETCH`, `CLOSE` and `DESCRIBE CURSOR` after it stop the run and ask for an answer; through ODBC they are refused, as for any cursor which is not open. Another `OPEN` opens it.
- An answer of its own with `sqlcode` for the `FETCH` keeps that SQLCODE, also 0 with `ANSI92ENTRY`; the other columns are put then.
- `SQLERRMC` after -19516 is "Cursor is duplicated" (hqm1742952528237), and after -19425 "NULL value returned but no indicator variable supplied" (`dbdata.htm` of Server Express 2.0 and 4.0 SP2; the table of 12.0 has no line for it). No page has a text for -19519: a program which looks at it is refused, and so is `SQLERRD(3)` after -19425.
- No page tells what the host variable has after such a NULL. The run goes on after the `FETCH`, and ends where a program of the run uses the item before it has another value: `D is used, but what is in it is not known, as it comes from a NULL without an indicator`. With `run` and compiled this is also so for an item to which it was moved, and in a program which got it. Java ends earlier, not yet otherwise: at a `MOVE` or `STRING` of the item, at a `CALL` which passes it to a program that uses it, when a program which got the NULL into its parameter comes back, and where a known part of the item is used. `SELECT INTO` of such a NULL is refused, as its page does not tell of it.
- `SQLSTATE` after the +1 of `EXECUTE IMMEDIATE` is on no page: a program which looks at it needs `sqlstate` in the answer.
- A row with another number of values than host variables, and a text longer than its host variable, are mistakes of the answer: the run stops. The database would set `SQLWARN3` and `SQLWARN1`; give the row as the program gets it, with `sqlwarn = [3]`.

**Who is affected**: programs of OpenESQL, interpreted, compiled or in Java.

| The program | Without this rule | Result | What to do |
| --- | --- | --- | --- |
| Opens an open cursor again with `ANSI92ENTRY` | The run stops: "is open already" | -19516 and `07005` | Nothing |
| Fetches from a cursor which is not open, with `ANSI92ENTRY` | The run stops: "is not open" or "is still open after" | -19519 and `24000` | Nothing |
| Fetches a NULL without an indicator, compiled | The run ends at the `FETCH`: "not supported in a compiled program" | The values of the table; the run ends where the item is used, and what the program displayed and wrote before that stays | Look at `SQLSTATE` before the item, or add an indicator |
| Reads `SQLERRMC` or `MFSQLMESSAGETEXT` after -19425, or has an `ERRORMAP` which looks for a text of it | The run ends at the look; the record does not fit | The text above; the record fits if the text has what it looks for | Look at the records of the error map which are for any SQLCODE |
| Ends the first program with `GOBACK RETURNING` or `GIVING` of an item which got such a NULL, with `run` | The value which the item had before was the exit status, without a word | The run ends there with "is used, but what is in it is not known", and the status 3 | Move a value to the item where `SQLSTATE` is `22002`, or add an indicator |
| Passes RETURN-CODE to a program which gets such a NULL into it, by a `CALL` with `RETURNING`, and then ends or comes back without an item, with `run` | The value which RETURN-CODE had before was the exit status, without a word, in the first program and in a called program with a system area (Micro Focus); a called program without a system area already ended with the message | The run ends there with the same message, and the status 3 | Move a value to RETURN-CODE after the `CALL` |
| The same, compiled | The run ended at the `FETCH`: "not supported in a compiled program" | The run ends where RETURN-CODE is given back, with the same message and the status 3, in every dialect | Move a value to RETURN-CODE after the `CALL` |
| Executes a query by `EXECUTE IMMEDIATE`, with answers | The run stops: "has rows" | +1 | Nothing |
| Reads `SQLERRMC` after -19516 of `CHECKDUPCURSOR` | Spaces | "Cursor is duplicated" | Nothing |
| Reads or closes a cursor after a second `OPEN` of it failed, with answers | The rows of the first `OPEN`, and 0 | The run stops: "the failed OPEN closed the cursor" | Look at SQLCODE after `OPEN`, or give the `FETCH` or `CLOSE` an answer |
| Closes a cursor after a second `OPEN` of it failed, through ODBC | 0 | The run stops: "which is not open" | Look at SQLCODE after `OPEN` |

A compiled run looks before each use of an item whether it is known, in all of its programs, when a statement or a use of one of them can leave an item or a field of the SQLCA not known (for instance a `FETCH` of OpenESQL with a host variable without an indicator or with a descriptor, `UNSAFE_NULL=YES`, or a look at a field of the SQLCA other than `SQLCODE`, as `SQLSTATE` or `SQLWARN2`). With a `FETCH` of OpenESQL whose host variables each have an indicator, and no such other statement or use in the run, there is no such look. Measured with programs without a screen, this took 0 to 3 % of the time while no NULL had come; the condition is of the whole run, so a program with an indicator on each host variable still gets the look where another statement or program of the run makes it arise.

With this answer a `FETCH` into `:N, :NAME, :PRICE` without indicators gives 0, `22002` and `SQLWARN2`, and `:N` and `:PRICE` get 1 and 1.5. With `ANSI92ENTRY` it gives -19425, and `:PRICE` stays as it was:

```toml
[[sql]]
statement = "SELECT A, B, C FROM T"
rows = [[1, { null = true }, 1.5], [2, "B2", 2.5]]
```

<a id="null-without-an-indicator"></a>
This program tests `SQLSTATE` before it uses the price, so it runs to its end in each way:

```cobol
      $SET SQL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 SQLSTATE PIC X(5).
       01 ITEM-NAME PIC X(10).
       01 ITEM-PRICE PIC S9(5)V99 COMP-3.
       01 SHOWN PIC ZZZZ9.99.
       PROCEDURE DIVISION.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT NAME, PRICE FROM ITEMS
           END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           PERFORM UNTIL SQLCODE NOT = 0
               IF SQLSTATE = "22002"
                   DISPLAY ITEM-NAME "NO PRICE"
               ELSE
                   MOVE ITEM-PRICE TO SHOWN
                   DISPLAY ITEM-NAME SHOWN
               END-IF
               EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           END-PERFORM
           STOP RUN.
```

```toml
format = 1

[[sql]]
statement = "SELECT NAME, PRICE FROM ITEMS"
rows = [["PENCIL", 1.5], ["PAPER", { null = true }], ["INK", 12]]
```

```
cobaltite run --dialect MF --input answers.toml PRICE.cbl
```

```
PENCIL        1.50
PAPER     NO PRICE
INK          12.00
```

With these answers the second `OPEN` gives -10000, and the `FETCH` after it -501:

```toml
[[sql]]
statement = "SELECT A FROM T"
rows = [["A1"]]

[[sql]]
statement = "SELECT A FROM T"
sqlcode = -10000

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

Tests: `checkdupcursor_of_open_esql`, `open_again_with_ansi92entry_before_its_answer_hrdbrhsqlo0a`, `fetch_of_a_cursor_not_open_with_ansi92entry_pih1742952490398_rbd1742951809525`, `null_without_an_indicator_in_fetch_of_open_esql_wyi1742952484157_iaf1742952518103`, `null_without_an_indicator_wyi1742952484157`, `example_of_the_guide`, `execute_immediate_which_returns_rows_ezh1742952515167`, `rows_which_do_not_fit_the_host_variables_of_open_esql_iaf1742952518103_ahi1742952516498`, `cursor_whose_second_open_failed_ssm1742952490517_upl1742952514415_elf1742952514882`; through ODBC: `cursor_whose_second_open_failed_through_odbc_ssm1742952490517_elf1742952514882`, `open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`, `null_without_an_indicator_in_fetch_through_odbc_wyi1742952484157`; compiled: `sql-ansi92-mf.cbl`, `sql-immediate-mf.cbl`, `a_fetch_of_open_esql_which_gets_null_without_an_indicator_wyi1742952484157`.

## Dates and times

A date, a time or a timestamp of the database is `{ date = "2026-12-07" }`, `{ time = "13:05:09" }` or `{ timestamp = "2026-12-07 13:05:09.123456" }`, as ISO 8601 has it, in rows and in `with`; it is only for OpenESQL, and only a `PIC X` host variable or one of the [SQL types](#sql-types-of-text-dates-and-times) of dates and times gets one. By default it gets it as written (GUID-E8BBD698, GUID-33CA5D04, GUID-E47A78EC, GUID-CEFF4D8D, GUID-B051F24F, GUID-297498B4):

- `DATE` (`USA` mm/dd/yyyy, `EUR` dd.mm.yyyy) and `DATEDELIM` change a date.
- `TIME` (`ISO` and `EUR` hh.mm.ss, `USA` hh:mm AM or PM) and `TIMEDELIM` change a time. `TIME=USA` refuses a time before 1 AM, as its page has 00:00 AM as a special case but does not tell whether such a time is put as 12 or as 00.
- `TSTAMPSEP` changes the character between the date and the time of a timestamp, which with `TSTAMPSEP='-'` is yyyy-mm-dd-hh.mm.ss; the fraction is as the cell has it, as how many digits there are depends on the platform.

With `DETECTDATE` (`CLIENT` or `PICX`) a `PIC X` host variable which is sent with a date, a time or a timestamp in those forms sends it as ISO 8601 has it, which is what `with` is for; with `TIME=USA` the minutes may be left out, and AM and PM are of either case after a space (HRDBRHSQLO0J).

- `DETECTDATE=SQLTYPE` is only for `SQLTYPE` host variables, which no longer depend on it.
- `DETECTDATE=SERVER` does so only for the parameters which the database has for a date, a time or a timestamp (xcz1742952523748 of Visual COBOL 12.0).
  - Through ODBC `SQLDescribeParam` tells the type; a column of characters gets the characters as they are. The driver is asked only where the two differ, and where it does not tell, the statement is refused. Test `detectdate_server_through_odbc_xcz1742952523748`.
  - The answers of a description do not tell the type, so a host variable which `CLIENT` would send otherwise is refused. Test `dates_and_times_of_open_esql`.

### SQL types of text, dates and times

The data types `SQL TYPE IS` of OpenESQL for text, dates and times make the items which their pages give, and each is one host variable. `TYPE` and `IS` may be left out, as in `03 mf-col-date sql type date` (`dbdtyp.htm` of Server Express 5.1).

| Type | Items (Visual COBOL 12.0) |
| --- | --- |
| `CHAR(n)`, `CHAR-VARYING(n)` | `PIC X(n)` (szi1742952543271, vae1742952543366) |
| `LONG-VARCHAR(n)` | a group of `-LEN PIC S9(9) COMP-5` and `-VAL PIC X(n)` (nlr1742952543465) |
| `DATE`, `TIME`, `TIMESTAMP`, `TIMESTAMP-OFFSET` | `PIC X(10)`, `X(8)`, `X(29)`, `X(36)` (igx1742952527848, wjt1742952527946, ymh1742952528027, jvj1742952544020) |
| `DATE-RECORD` | a group of `-YEAR`, `-MONTH`, `-DAY`, all `COMP-5` (ick1742952543825) |
| `TIME-RECORD` | a group of `-HOUR`, `-MIN`, `-SEC` (guj1742952543923) |
| `TIMESTAMP-RECORD` | those of both, and `-FRAC PIC 9(9) COMP-5` (rkz1742952528124) |
| `TIMESTAMP-OFFSET-RECORD` | those of `TIMESTAMP-RECORD`, `-TZ-HOUR` and `-TZ-MIN` (iht1742952544101) |

- `CHAR-VARYING` is sent without the spaces at its end, and as one space if it is all spaces, whatever `PICXBINDING` says. `LONG-VARCHAR` is sent as the text which its length tells, and gets the length of what came.
- `DATE`, `TIME` and `TIMESTAMP` are sent as ISO 8601 has them when their text is in the format of `DATE`, `TIME` and `TSTAMPSEP`, also without `DETECTDATE` (xcz1742952523748). In `with`, such a value is `{ date = ... }`, `{ time = ... }` or `{ timestamp = ... }`. Another text goes as it is.
- A record is sent as a date, a time or a timestamp too, and gets its items from one. Its fraction is sent "left justified": 678000000 is .678.
- In a description a value with an offset is a text, `'1994-05-24 12:34:00.000 +02:00'`.
- The program stops, before anything is sent or stored, at a record which holds no date or time, such as month 13; at an offset whose hours and minutes are of different sign; at a value of another type for a record; and at a time with a fraction for a `TIME-RECORD`, which has no item for it. A fraction of zeros, `13:05:09.0000000`, is taken.
- A fraction which is not 0 for a record is the point `USQ135`, refused by default; `unguaranteed` gives the number of its digits, 678 for .678. An offset before UTC with minutes, as `-02:30`, for a `TIMESTAMP-OFFSET-RECORD` is the point `USQ136`, refused by default; `unguaranteed` gives the minutes the sign of the hour, -2 and -30 ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- Without OpenESQL (`sql = "openesql"` or the directive `SQL`) these are no host variables, as they are "OpenESQL only", but for `TIMESTAMP`, which is of "OpenESQL and DB2 ECM" (ymh1742952528027): with another precompiler for the dialect MF it is a `PIC X(29)` host variable. Test `timestamp_of_db2_ecm_ymh1742952528027_goy1742952541121`.
- Tests `characters_of_sql_types_of_open_esql_szi1742952543271_vae1742952543366_nlr1742952543465`, `dates_of_sql_types_of_open_esql_igx1742952527848_wjt1742952527946_ymh1742952528027_xcz1742952523748`, `records_of_dates_of_open_esql_ick1742952543825_guj1742952543923_rkz1742952528124_iht1742952544101`, `fractions_and_offsets_of_records_usq135_usq136_rkz1742952528124_iht1742952544101`, `sql_types_of_openesql_szi1742952543271_to_iht1742952544101_dbdtyp`, `sql_types_of_open_esql_without_it_szi1742952543271_ick1742952543825`; through ODBC `sql_types_through_odbc_vae1742952543366_nlr1742952543465_ick1742952543825_rkz1742952528124`.

### SET OPTION of dates and times

`SET OPTION DATE`, `TIME`, `DATEDELIM`, `TIMEDELIM`, `TSTAMPSEP` and `DETECTDATE` set the option of the directive of the same name for the statements which run after it, with the answers of a description and with a database through ODBC, with `=` or without (SET OPTION, zao1742952516965 of Visual COBOL 12.0). In Java too, with the answers.

- With the answers of a description the statement gets its SQLCODE as any other, such as from `other-sql`; one which ends with an error sets nothing.
- The values are those of the directive: `DATE` and `TIME` `ODBC`, `ISO`, `USA`, `EUR` and `JIS`; one character for `DATEDELIM`, `TIMEDELIM` and `TSTAMPSEP`, also the quote (`''''` or `"'"`); `DETECTDATE` `CLIENT` and `OFF`, and `SERVER` through ODBC. A delimiter which was set stays when the format changes (DATEDELIM, erg1742952523196).
- Which source files it is for is the point `USQ098`: refused where a statement of another source file gets or sends a date, a time or a timestamp which would differ, by default and at `measured`; `unguaranteed` takes it for its own source file, as the directives are.
- `DEFAULT` is the default format; where the directive gave another, whether it goes back to that is the point `USQ099`: refused by default and at `measured`, that of the directive at `unguaranteed`.
- `TIME EXTERNAL`, which the page of `TIME` does not have (lnr1742952483182), is the point `USQ100`, refused at every level. `DATE EXTERNAL`, a format of Oracle (gxg1742952483267), `DETECTDATE SERVER` with the answers of a description, and a host variable for these options, which the page has only for the others, are refused.
- `SET OPTION`, of any option, in the text of `PREPARE` or `EXECUTE IMMEDIATE` is refused as not supported yet, before an answer is looked for or the driver is asked: it is done only as a static statement.
- Tests `set_option_of_dates_and_times_zao1742952516965`, `set_option_of_dates_refused_zao1742952516965_usq099_usq100`, `set_option_in_another_source_file_zao1742952516965_usq098`.

## Error maps

With `ERRORMAP=NAME` a statement which ends with another SQLCODE than 0 or another SQLSTATE than `00000` gets its SQLCODE, SQLSTATE and message from the error map `NAME` in `error-maps`, its name as written (GUID-E6B632EE, GUID-7736738D). `WHENEVER` looks at the new SQLCODE.

- The records are those of the .emap file, each a text: the SQLCODE, the SQLSTATE, what the message has to have, the new SQLCODE, the new SQLSTATE and, if there is one, the new message.
- 0 and `00000` are for any SQLCODE and SQLSTATE, and an empty part of the message for any message; what it has to have is looked for in its case, and a value in single or double quotes may have commas and keeps its spaces.
- The first record which is for the statement is taken; `~` as the new message leaves the message as spaces with an `SQLERRML` of 0, and without one it is kept.
- Refused: `~` as what the message has to have, as the page tells `~` only as what the message becomes; and `SET ERRORMAP`.

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

## The other options

The other options (HRDBRHSQLO03). An option which OpenESQL does not have is refused.

Taken, with what they do here:

- `PICXBINARY` lets a `PIC X` host variable get the bytes of a binary column (`{ hex = "..." }`) as they are, as many as it has; without it, the default, that is refused, as the page does not tell what it gets then, but an item `SQL TYPE IS BINARY(n)` gets them (GUID-4C913416).
- `TESTSQLSTATE` has `WHENEVER` go by the class of SQLSTATE, as its example has it: 01 is `SQLWARNING`, any other than 00, 01 and 02 `SQLERROR`. The answer of an error then needs `sqlstate`, and `WHENEVER NOT FOUND` other than `CONTINUE` is refused, as the example has no code for it (GUID-299C4668).
- With `GEN-HV-FROM-GROUP` a group of groups after `INTO` of `FETCH` or a singleton `SELECT` is its elementary items, in their order; without it, and elsewhere, it is refused, as the precompiler gives COBES0103 (GUID-244188B3).
- `GEN-SQLCA` gives the program the SQLCA that `EXEC SQL INCLUDE SQLCA` would, without the statement (GUID-F3AFCCF2; test `gen_sqlca_of_open_esql_guid_f3afccf2`):
  - its layout and values are those of the SQLCA data structure (HRDBRHESQL15), and its names can be qualified by the groups around them;
  - refused where the program declares `SQLCA` itself: more than one definition is the error COBES0003 (HRDBRHSQLE01), and STDSQL(YES), which the page calls equivalent, forbids it too (Db2 12 SQL Reference SC27-8859-02, "SQL standard language");
  - where the program declares `SQLCODE` or `SQLSTATE` itself at level 01 or 77, those names mean its items, which receive the values of the SQLCA's fields after each `EXEC SQL` statement; the SQLCA keeps its own under other names, and defines the one of the two that the program does not declare (BKDBDBESQLS015; GUID-F3AFCCF2, "equivalent to STDSQL(YES)"; Db2 12 SQL Reference SC27-8859-02, "SQL standard language", p. 334-335; tests `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, `gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`; [evidence](../../evidence/sql.md#openesql-gen-sqlca));
  - refused where that `SQLCODE` is not `PIC S9(9)` `BINARY`, `COMP`, `COMP-4` or `COMP-5`, that `SQLSTATE` not `PIC X(5)`, either has `OCCURS`, is in a group, is declared twice or is outside the WORKING-STORAGE and LOCAL-STORAGE SECTION: no Micro Focus page gives their pictures, and these are the rules of Db2 with STDSQL(YES) (Db2 12 Application Programming and SQL Guide SC27-8845-02, p. 323-324; test `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`);
  - refused where the program then names the SQLCA's own field, as `SQLCODE OF SQLCA`: it has another name there (SQLCADE in Db2), which no Micro Focus page gives;
  - refused where the program declares any other name of that SQLCA (`SQLERRD`, `SQLWARN0`, `SQLEXT` and so on), or brings it with `EXEC SQL INCLUDE SQLCA`: the name is then declared twice, and no page tells which one it means;
  - refused in nested programs, which OpenESQL does not support (COBES0004);
  - not yet in Java, which refuses such a program.

These change nothing here:

- `ACCESS` and `BIND`, which make stored procedures of SQL Server of the statements (GUID-1C2B755B, GUID-ABD2838D);
- `ALLOWSERVERSELECT`, which passes a `SELECT` that the precompiler does not know on to the server, as the answers are for the text as it is written (GUID-800C6712);
- `CONCAT=33` and `NOT=172`, the defaults;
- `DESCRIBEDTCHAR`, `DESCRIBEDTREC`, `DESCRIBEVARCHAR49` and `DESCRIBEVARCHARPICX`, as `type` in `columns` is the SQLTYPE which `DESCRIBE` puts (GUID-158F8CE2, GUID-D9FDAD96, GUID-AE7E4012, GUID-56744C9F);
- `ESQLVERSION=1.0`, `3.0` (the default) and `3.1`, as only 2.0 changes the defaults of `SET CONCURRENCY` and `SET SCROLLOPTION` (HRDBRHESQL0V, HRDBRHESQL0Y), and 3.1 only gives longer messages (HRDBRHSQLO0K); `ESQLVERSION=2.0` is above;
- what only shapes the code of the precompiler, `GEN-CC2`, `GEN-CLASS-VAR`, `IGNORE-NESTED`, `JIT`, `PRE` and `OPTPER` (GUID-0891C8D3, GUID-8D21CEC7, HRDBRHSQLO0O, HRDBRHSQLO16, HRDBRHSQLO0X, GUID-5F42D98C);
- `IGNORESCHEMAERRORS`, for `CHECK` at compile time (GUID-5F8603A6);
- `INIT=PROT`, which protects the database when the program ends abnormally (HRDBRHSQLO0P);
- `MARS`, `PARAMARRAY` and `RESULTARRAY`, how SQL Server sends result sets and how ODBC binds arrays (HRDBRHSQLO17, HRDBRHSQLO0V, HRDBRHSQLO10);
- `ODBCVER=20`, the default (GUID-0D50DB78);
- `OPTIMIZECURSORS=YES`, memory and locks (GUID-9800783A);
- `OPTION=`, which is the option it names (GUID-B3314EA8);
- `QUALFIX`, the names of host variables in the messages of the database (GUID-A06C691A);
- `SAVE-RETURN-CODE`, as the statements do not change `RETURN-CODE` (GUID-9EF40673);
- `TRANSACTION=LOCAL`, the default (GUID-89019343);
- `USECURLIB`, the cursor library of ODBC (HRDBRHSQLO15);
- `WHERECURRENT`, what PostgreSQL and MySQL need for positioned `UPDATE` and `DELETE` (GUID-DC52546D).

Refused:

- `CONCAT` and `NOT` with other codes, as their pages do not tell what the character then becomes in the statement, and that of `CONCAT` gives 33, which is `!`, for `|` (HRDBRHSQLO0C, HRDBRHSQLO0S);
- `GEN-INIT-FLAG`, as no page tells the picture or the values of SQL-INIT-FLAG (HRDBRHSQLO0N);
- `INIT` without `DB`, or with a secret of the vault (`MFV_...`) in `PASS`; see `INIT` below;
- `JNDI` and `JNDIENC`, which are only for `DBMAN=JDBC` (GUID-32A34C25);
- `ODBCVER=30` and `38`, as `ODBCV3` is;
- `OPTIMIZECURSORS=NO`, which does what Visual COBOL did before 3.0;
- `OPTION=OPTIMIZESPCURSORS`, which its page only names;
- `NOSAVE-RETURN-CODE`, as its page does not tell what `RETURN-CODE` then gets;
- `SPDISPLAY`, which writes the information messages of SQL Server, which the answers do not have (GUID-542FD1FD);
- `TRANSACTION=GLOBAL` and `MIXED`, with a distributed transaction manager (GUID-89019343);
- `XAID`, the connection of an XAR of an Enterprise Server region (GUID-61CB4D2C).

## Where OpenESQL differs from Db2

The rows of `OPEN` are those which the `FETCH` statements get, also for a `KEYSET` or `DYNAMIC` cursor,
which shows what is changed in the rows while it is open. Where OpenESQL differs from Db2:

- `DECLARE C1 CURSOR FOR S`, of a prepared statement, can have `FOR READ ONLY` or `FOR UPDATE [OF columns]` behind it (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0). Refused: `FOR UPDATE` of a cursor declared `READ ONLY` or `FAST FORWARD`, and, through ODBC, a prepared text which has the other clause, as no page says which one wins. Tests `prepared_cursor_for_read_only_and_update_dbdyna_vrs1742952484075`, `prepared_cursor_for_read_only_through_odbc_vrs1742952484075`.
- `INCLUDE sqlca` finds the SQLCA of OpenESQL in either case, on every platform (GUID-0BEAA445 of Visual COBOL 9.0, rfw1742951802437 of Enterprise Developer 12.0). A file `sqlca.cpy` of your own in a folder of copybooks comes first. Test `sqlca_of_openesql_in_lower_case_guid_0beaa445_rfw1742951802437`.
- A `COPY` statement of COBOL between `EXEC SQL` and `END-EXEC` is carried out (HRLHLHCOMP02 of Enterprise Developer 2.1; no page of OpenESQL speaks of it, [evidence](../../evidence/sql.md#copy-in-exec-sql)); with Db2 it [is refused](procobol-options.md#procobol-exec-sql-in-replacing) (SC27-8845-02, p. 289). Test `source_cases`.
- `CALL ... INTO :result` is refused: OpenESQL has it for the directive `PROCOB`, which "Applies to .NET applications only" (iwp1742952484631, iaq1742951816041). `:result = CALL ...` gives the return value of a stored procedure. Test `call_into_of_open_esql_iaq1742951816041_iwp1742952484631`.
- `WHENEVER SQLWARNING` is for the SQLCODE +1; another positive one than 100 is for none of the conditions.
- A single-row `SELECT ... INTO` whose answer has more rows keeps the first, with SQLCODE +1, `SQLSTATE` `21000` and
  `SQLWARN4`, unless the answer has `sqlcode`; with `NOCHECKSINGLETON` with 0 and `00000` (HRDBRHSQLO0B). With
  `CHECKSINGLETON` (-811) or `ANSI92ENTRY` (-1) it is refused without `sqlcode`, as the pages do not tell what
  the host variables get then.
- `FETCH` puts the rows which it got into `SQLERRD(3)`, "the number of rows actually fetched" by it, also with `FOR :N` and tables, and also when its rows come from an answer of its own: it is not a running total, as it is for Pro*COBOL (FETCH, HRDBRHESQL0I). Test `cursors_of_open_esql`.
  - A `FOR` larger than the tables is their size, as it is "the maximum number of host array elements processed" (the same page, INSERT HRDBRHESQL0K, SELECT INTO HRDBRHESQL0T).
  - The point `USQ089` ("no value" in [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)): a `FETCH` into tables which gets some rows, but fewer than their elements. The page gives 100 when "there are no more rows to fetch", but no page gives the SQLCODE of this one. From the rows of an `OPEN` it is refused at every level, before the tables get anything; its own answer needs `sqlcode`.
- An item `MFSQLMESSAGETEXT` of its own, `PIC X(n)`, gets the whole `message` of the answer whenever SQLCODE is
  not 0, also beyond the 70 bytes of `SQLERRMC`, and stays as it is otherwise (BKDBDBESQLS015).
- `SQLERRD(1)` and `SQLERRD(2)` are the number and the severity of an error of the server. A program which
  looks at them is refused, as the description does not give them, also by another name of their storage, as
  that of an item which redefines the SQLCA. One which moves the SQLCA as a whole or passes it on is not
  refused but warned of: the two then have what the program put there itself, not the number and the severity ([The SQLCA as a whole](sql.md#the-sqlca-as-a-whole)).
- An error of OpenESQL itself, as -19701, has no SQLSTATE (hqm1742952528237). A program ends where it looks at SQLSTATE after one, also in a copy of the SQLCA ([The SQLCA as a whole](sql.md#the-sqlca-as-a-whole)); with `TESTSQLSTATE` it is refused at the statement.
- `sqlwarn` can set `SQLWARN2` to `SQLWARN4`. A 5 is refused: `SQLWARN5` is reserved in the SQLCA of OpenESQL (iaf1742952518103).

What is still refused is in [compatibility.md](../../dialects/compatibility/README.md#precompilers).

## A database through ODBC

OpenESQL does not fix the database: a native program reaches whatever database its ODBC data source names at run time. So Cobaltite needs `[database] kind` to know it. Part of it is built: with the cargo feature `odbc` and `[database]` of an ODBC kind, the statements of [What runs through ODBC](#what-runs-through-odbc) go to the database, and the others are refused. Search record: [evidence.md](../../evidence/sql.md#openesql-odbc).

How OpenESQL finds the database:

- Native code goes through ODBC. `DBMAN=ODBC`, the default for native code, "Uses any ODBC drivers and data providers" and "Connects to one or more ODBC data sources" (ivi1742952477591 and lnp1742952472170 of Visual COBOL 12.0, GUID-59EAB9A1 of 11.0). OpenESQL "supports access to relational databases using ODBC 3.0-compliant drivers" (txg1742951277566).
- The database is the one of the data source which `CONNECT` names: a DSN, a connection string of ODBC, or "the default ODBC data source" when it names none (bcj1764777205979 of 12.0, HRDBRHESQL07 of 11.0).
- With `INIT` the program connects at the start, to the data source which `DB` names, with the login of `PASS`. It is a `CONNECT` of the default connection before the first statement. Tests `init_with_answers_ibk1742952485065`, `init_db_and_pass_of_open_esql_ibk1742952485065_njx1742952484881_kwt1742952485167`.
  - `DB` is required: "At run time, DB is required when you set SQL(INIT)" (njx1742952484881 of 12.0). `PASS` is `userid.password` or a password; `MFV_...`, a secret of the vault of Enterprise Server (kwt1742952485167), is refused.
  - A program in another one does not connect at its start.
  - The password of a `CONNECT`, in each form of the grammar, is shown as `***`: in messages, in the record of the statements (`run --json`, `cobaltite sql`), in `cobaltite ir`, in the graph of `cobaltite analyze` ([Passwords](../../ai/graph-export/README.md#passwords)) and in the comments of the Java translation, and `PASS` in the messages about the SQL directive. What of a `CONNECT` the grammar does not know is hidden as well. The answers are for the text as it is, and the translated program holds the password, as the source does. Tests `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`, `passwords_of_connect_are_not_shown_bcj1764777205979`, `password_of_init_is_not_shown_kwt1742952485167`, `run_shows_no_password_of_connect_bcj1764777205979`, `comments_have_no_password_bcj1764777205979`.
  - A program with `INIT` which starts after a statement of EXEC SQL was executed, or which has `ENTRY`, is the point `USQ111`. Test `init_in_a_later_program_usq111_ibk1742952485065`.
  - `INIT=PROT` and `INIT=P` make "exit handling code only", and no connection. Changes which no `COMMIT` ended are rolled back when a run fails, with them or without.
  - Net Express 3.0, OpenESQL, 7.4 Database Connections: "the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option" (dbesql.htm).
  - `DB` is "The name of the data source to connect to" (Net Express 3.0 to 4.0, Server Express 2.0 to 5.1 rhsqlo0g) and "An ODBC DSN" for the ODBC run time (HRDBRHSQLO0G of 11.0, njx1742952484881 of 12.0, also in the Linux/UNIX book of 12.0).
  - `INIT` takes no name: its values are `INIT`, `INIT=PROT` and `INIT=P`, and "you can use it with the DB and PASS SQL compiler directive options" (ibk1742952485065 of 12.0, HRDBRHSQLO0P of 8.0).
  - `INIT=S` and `INIT=X` are refused. The Comments of ibk1742952485065 name them ("instead of using INIT, INIT=S or INIT=X"), but they are values of the `INIT` of the Db2 preprocessor, `INIT[={[PROT|P] | S | X}]`: `INIT=S` connects in shared mode as `INIT` does, and `INIT=X` "Generates a CONNECT statement in exclusive mode" (pev1742952501134 of 12.0).
  - The syntax of the OpenESQL `INIT` has neither, in any version: ibk1742952485065, HRDBRHSQLO0P of 3.0 to 11.0, `[NO]INIT` in Server Express 4.0 SP2 dbesql.htm and 5.1 WP2 rhsqlo0p.
  - The overview page Database Connections has "INIT - to identify the data source name" and "DB - to identify the database" (GUID-CFEF4211 of 8.0 and 11.0, nbj1742952474252 of 12.0). It is the only page that says so, and `INIT` has no value with which it could name one, so the pages of the options win.
- No directive chooses the database. `TARGETDB` only tunes for one: "Set this directive if you want to optimize performance for a specific data source", default `NOTARGETDB` (HRDBRHSQLO12; qqt1742952490982 of 12.0, which adds `PGSQL` and `PGSQLAWS`). These two are refused, as the rules here follow 11.0.
- What `TARGETDB` changes: `FOR READ ONLY` is kept only with `DB2`; `AUTOFETCH` works only with `MSSQLSERVER` (HRDBRHSQLO07); `BEHAVIOR` needs `TARGETDB` of `DB2`, `ORACLE` or `MSSQLSERVER` before it (COBES0201, GUID-34A47026); `UPD_CURSOR=DYNAMIC` is an error with `ORACLE` (COBES0208, GUID-BE5DA735). Both errors are refused here, the second in either order (test `behavior_of_open_esql`).
- `DIALECT` of Enterprise Developer (HCOSS, HCOPG) rewrites Db2 SQL into T-SQL or PostgreSQL (tko1742951800123, ogr1742952786371 of Enterprise Developer 12.0). `DIALECT=NONE`, the default, is "Equivalent to not specifying DIALECT" and is taken. `MAINFRAME` and `MIXED` are refused.
- `DIALECT` is an option of Enterprise Developer only, not of Visual COBOL.
  - Enterprise Developer 12.0 lists it under "SQL Compiler Directive Options - HCOSS" (rtw1742951807493) and "- HCOPG" (aod1742952786018), not in the general list (iog1742952486558), which both products share.
  - The contents of Visual COBOL 12.0, for Visual Studio and for Eclipse on Linux/UNIX, have neither `DIALECT` nor those two lists.
  - "Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)" (rme1742952214503 of Enterprise Developer 12.0).
- Statement prefixes (`EXEC SQL [prefix] ...`) are syntax of Enterprise Developer. `[NOPLAN]` is taken as Enterprise Developer takes it with `DIALECT=NONE`; `[MAINFRAME]` and `[NODIALECT]` are refused, as `DIALECT` is `NONE`.
  - The prefixes are `[NOPLAN]`, `[MAINFRAME]` and `[NODIALECT]` (omn1742951800388, HCOSS); HCOPG has only `[MAINFRAME]` and `[NODIALECT]` (pul1742952785439).
  - Both pages: "Statement prefixes must be used in conjunction with the DIALECT compiler directive option". `DIALECT` is an option of Enterprise Developer only (above), and no page of Visual COBOL has `NOPLAN` or `DIALECT`.
  - `NONE` "Supports only the [NOPLAN] statement prefix" (tko1742951800123). With `NONE`, `[MAINFRAME]` and `[NODIALECT]` "cause compilation errors"; "However, you can specify the [NOPLAN] prefix on statements of your choice" (yke1742951800539). These pages speak of `NONE` itself, "Equivalent to not specifying DIALECT", so for `[NOPLAN]` they win over the line on dependencies.
  - Cobaltite does not tell Visual COBOL from Enterprise Developer. No page says what Visual COBOL does with a prefix.
  - `[NOPLAN]`: "The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time" (omn1742951800388). Its Example 1 adds the bind script of `BIND` and the stored procedures of `ACCESS`.
  - Cobaltite writes none of these outputs, and every statement goes to the database when it runs, so a `[NOPLAN]` statement runs as the others do. This is Cobaltite's decision: no page says how a statement treated "as dynamic SQL at run time" differs in its results from the same statement without the prefix.
  - With `TARGETDB` of PostgreSQL (`POSTGRESQL`, `PGSQL`, `PGSQLAWS`, qqt1742952490982) `[NOPLAN]` is refused too: the `DIALECT` page of HCOPG lists no prefix for `NONE`, and its prefix page has no `[NOPLAN]` (ogr1742952786371, pul1742952785439). The two `DIALECT` pages differ here, and no page says which one holds for `NONE`.
  - Parsed before the statement, which goes to the database without them; refused before the program runs, in either division. A prefix before `INCLUDE` is refused too: the preprocessor copies a member only right after `EXEC SQL`, and the pages give the prefixes for SQL statements only. Strict mode reports each prefix, as Visual COBOL 11.0 has no `DIALECT` (HRDBRHSQLO03). Tests `statement_prefixes_of_open_esql_omn1742951800388`, `statement_prefixes_omn1742951800388`, `other_precompilers_in_open_esql`.

What `kind` decides:

| `kind` | Data source | What it decides |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | a real SQL Server only; `AS db_name` of `CONNECT` is also the database (bcj1764777205979) |
| `"sqlserver:V"`, as `"sqlserver:2022"` | the same | also allows Cobaltite's T-SQL interpreter, built from the T-SQL reference of that version |
| `"postgresql"` | psqlODBC | `ALLOWNULLCHAR` is refused, as PostgreSQL does not take NUL in `CHAR` (HRDBRHSQLO04); positioned `UPDATE` and `DELETE` need the pseudo-column `oid` (GUID-DC52546D) |
| `"mysql"` | MySQL Connector/ODBC | positioned `UPDATE` and `DELETE` need `_rowid` (GUID-DC52546D) |
| `"db2"` | IBM Db2 ODBC driver | Db2's SQL |

- OpenESQL takes only the statements it knows, and inside them the SQL is the server's. It removes a `FOR READ ONLY` which it adds itself unless `TARGETDB=DB2` (HRDBRHSQLO12), and a `SELECT` which it does not recognise is an error with `NOALLOWSERVERSELECT`, the default, and goes to the server as written with `ALLOWSERVERSELECT` (GUID-800C6712).
  - With `NOALLOWSERVERSELECT` a `SELECT` which Cobaltite's grammar does not know is refused, as no page lists which `SELECT`s OpenESQL recognises.
- Stored procedures differ by database: "stored procedure calls are much less portable between data sources than other OpenESQL statements" (yiw1742952217328).
- `kind` does not change SQLSTATE or SQLCODE (below): they are OpenESQL's rules for every driver.
- Oracle through ODBC is out of scope, not a gap: the pages allow it, but Oracle has Pro\*COBOL (`sql = "oracle"`).

The forms of `CONNECT` (bcj1764777205979, HRDBRHESQL07):

| Form | What the driver gets |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | the DSN `ds` with user `u` and password `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | the same |
| 3 `CONNECT WITH PROMPT` | refused |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | disconnects |
| 5 `CONNECT DSN conn`, 6 `CONNECT USING conn [AS name]` | the text `conn` as an ODBC connection string |

- `WITH NO PROMPT` is taken and connects as the same form without the clause does; neither prompts. This is Cobaltite's decision: no page in any version describes `WITH NO PROMPT`, nor says whether a form without `WITH PROMPT` prompts. The clause is only in the syntax diagrams (Server Express 2.0 to 5.1, Visual COBOL and Enterprise Developer 3.0 to 12.0).
  - Prompting is stated only of `WITH PROMPT`: "To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT" (bcj1764777205979 of 12.0, rhesql07 of Server Express 5.1 WP2).
  - The explicit `NO` hints that the default could differ, as ODBC itself has a mode that prompts only for missing details. No OpenESQL page says what a form without the clause asks of the driver.
  - The sample connect.app of Net Express 3.0 and 3.1 (dbesql.htm) shows a dialog only in its fifth test, after "Four tests which perform connects and disconnects using a variety of syntax options"; the page does not say which syntax each test uses.
- `WITH PROMPT`, which forms 1, 2 and 6 may have too, is refused in every form. The manuals leave its effect to the platform: a dialog of the ODBC run time on Windows, "no effect" on UNIX in Server Express 2.0 to 4.0, and nothing said for UNIX in Server Express 5.1 and the Linux/UNIX book of Visual COBOL 12.0. Cobaltite does not pick one platform's rule.
  - On Windows the ODBC run time prompts, a dialog (the sentence above).
  - "The WITH PROMPT option has no effect in a UNIX environment" (Server Express 2.0, 2.0.11 SP1, 2.2 SP1 and 4.0, dbembe.htm). Server Express 5.1 and the Linux/UNIX book of Visual COBOL 12.0 have the same syntax without that note.
  - With Oracle OCI, "WITH PROMPT parameter on CONNECT statement (not available on UNIX)" is among what is not supported (dbesql.htm of Net Express 5.0, 5.0 WS3, 5.1 WP1 and 6.0, and of Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2, 5.0 and 5.1 WP2). Net Express 4.0 has the item without "(not available on UNIX)".
  - "The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)" (bcj1764777205979).
- `CONNECT RESET` takes `CURRENT`, `DEFAULT` or `ALL`, which the page lists for `name`; another name is refused, though the page says "Resets (disconnects) the specified connection".
- `RETURNING :out` gets the connection string which the driver gives back.
- OS authentication, a user of one `/` with spaces or no password, or no user at all, is stated "When using Oracle, DB2 or SQL Server". With `kind = "postgresql"` or `"mysql"` it is refused.
- `connect` of `[database]` is then the default data source: for `CONNECT` without one. `INIT` takes its data source from `DB`.
- `INIT` whose connection fails gives SQLCODE -1, "Autoconnect failure" (hqm1742952528237, HRDBRHESQL17), and the program has to "check SQLCODE immediately on startup". The next statement is then -19701. Those pages give no SQLSTATE for -1, so a program ends where it looks at SQLSTATE. Test `init_through_odbc_hqm1742952528237`.
- The errors of OpenESQL itself (hqm1742952528237 of the messages of 12.0): -19701 and -19702, a connection which does not exist; -19703, the connection could not be made; -19707, a name used twice.

SQLCODE and SQLSTATE come from the diagnostics of the driver:

- SQLSTATE is what the driver gives. Class `01` is a warning with SQLCODE 1; any other class but `IM` is an error with SQLCODE -10000 (fne1742952527671 of the messages of 12.0, HRDBRHESQL16 of 11.0, rhesql16 of Server Express 5.1 WP2).
- The SQLCODE page has "database-provided SQLCODE values", but its only value for an error of ODBC is -10000, with the first message of `SQLError` (hqm1742952528237; HRDBRHESQL17 from 8.0 on). So an error of the driver is -10000.
- No more rows is 100 with `02000`, an exception to the classes above: `FETCH` (HRDBRHESQL0I; wyi1742952484157 of 12.0) and `GET NEXT RESULT SET` (GUID-B5756FC8).
- `ANSI92ENTRY`, `CHECKDUPCURSOR` and `CHECKSINGLETON` "can affect" SQLCODE, SQLSTATE and SQLWARN (hqm1742952528237). They do so as in [Options which change what statements give](#options-which-change-what-statements-give) and [Where OpenESQL differs from Db2](#where-openesql-differs-from-db2), and what is refused there stays refused with the database.
- The message goes to `SQLERRMC`, 70 bytes, and to `MFSQLMESSAGETEXT` as for an answer (BKDBDBESQLS015). `ERRORMAP` is applied after it (rzl1742952189757).
- Refused: class `IM`, as no page gives its SQLCODE; and a program which reads `SQLERRD(1)` or `SQLERRD(2)`, "SQL server error number" and "SQL server severity" (iaf1742952518103 of 12.0, rhesql15 of Server Express 5.1 WP2), as no page says what of the diagnostics of ODBC they get.

Host variables:

- Output follows the table of HRDBRHESQL13 (uie1742952528511 of 12.0), from the ODBC type to the COBOL item:
  - `SQL_CHAR(n)` and `SQL_VARCHAR(n)`: `PIC X(n)`; `SQL_NCHAR(n)` and `SQL_NVARCHAR(n)`: `PIC X(n)` or `PIC N(n)`.
  - `SQL_LONGVARCHAR`: `PIC X(max)` or `SQL TYPE LONG-VARCHAR(max)`; `SQL_NTEXT`: `PIC X(max)` or `PIC N(max)`.
  - `SQL_DECIMAL(p,s)` and `SQL_NUMERIC(p,s)`: `PIC S9(p-s)V9(s) COMP-3`. An unsigned packed decimal is refused: "OpenESQL doesn't support using unsigned packed decimal host variables".
  - `SQL_SMALLINT`, `SQL_BIT` and `SQL_TINYINT`: `PIC S9(4) COMP-5`; `SQL_INTEGER`: `PIC S9(9) COMP-5`; `SQL_BIGINT`: `PIC S9(18) COMP-3`. With the rules of Micro Focus COMP-5 takes what its bytes hold, -32768 to 32767 in `PIC S9(4)` (HRLHLHCLANU943).
  - A binary item of more than 8 bytes (19 digits or more, `X(9)` to `X(16)`) is refused as a host variable: `BIGINT`, the largest integer, has 8 bytes, as `PIC S9(18) COMP-5`, `PIC X(8) COMP-5` or `PIC X(8) COMP-X` (BKDBDBDTYPS008; test `binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008`).
  - `SQL_REAL`: `COMP-1`; `SQL_FLOAT` and `SQL_DOUBLE`: `COMP-2`.
  - `SQL_BINARY(n)`, `SQL_VARBINARY(n)` and `SQL_LONGVARBINARY`: `SQL TYPE BINARY(n)`, `VARBINARY(n)` and `LONG-VARBINARY(max)`.
  - `SQL_DATE` and `SQL_TYPE_DATE`: `PIC X(10)` or `SQL TYPE DATE`, yyyy-mm-dd.
  - `SQL_TIME`, `SQL_TYPE_TIME` and `SQL_SS_TIME2`: `PIC X(8)`, `SQL TYPE TIME` or `SQL TYPE TIME-RECORD`, hh:mm:ss.
  - `SQL_TIMESTAMP` and `SQL_TYPE_TIMESTAMP`: `PIC X(29)`, `SQL TYPE TIMESTAMP` or `SQL TYPE TIMESTAMP-RECORD`.
  - `SQL_SS_TIMESTAMPOFFSET`: `PIC X(34)`, with the offset +/-hh:mm.
  - The options of [Dates and times](#dates-and-times) apply to the `PIC X` forms.
- Input, from the COBOL item to the SQL type, follows "COBOL to SQL Data Type Mapping" (djy1742952468182 of 12.0) and the pages of SQL Data Types which it names (vup1742952488715).

What executes the procedures, as `plsql` does for Pro\*COBOL:

- `"database"`: the database, through `CALL` or `EXECSP`.
- `"interpreter"`: Cobaltite's T-SQL interpreter, only with a versioned kind such as `"sqlserver:2022"`.
- `"mock"`: the answers of the file.
- The key is `tsql`: `tsql = "database" | "interpreter" | "mock"`.

Which database checks it:

- PostgreSQL with psqlODBC and unixODBC: open, so it can run on the build machine; first. `WHERECURRENT`, which PostgreSQL and MySQL need, holds on Linux too.
  - Its page is in the Linux/UNIX book of Visual COBOL 12.0 (hff1742952527287 of `visualcoboleclux_ug_120`), with no note of the platform.
  - The note "本トピックは Windows 環境にのみ該当します" (this topic applies to Windows only) is shown on the Japanese page of Visual COBOL and Enterprise Developer 4.0 (GUID-DC52546D). From 5.0 to 11.0 it is inside an HTML comment, not shown; the Japanese pages of 9.0 and the English pages of 5.0 to 12.0 do not have it. The later manuals win.
- SQL Server, MySQL and Db2 are not checked against a database: their kinds stay ◐, "not checked against a database".
- The Java translation uses each database's JDBC driver, as Pro\*COBOL does, and the cross-check tests keep it equal to the Rust side. `DBMAN=JDBC` itself, OpenESQL's own JVM path, stays refused.

### What runs through ODBC

With the cargo feature `odbc` and `[database]` of an ODBC kind, these statements of OpenESQL go to the database, through unixODBC or the driver manager of Windows; the rest of the rules of OpenESQL apply to what the driver gives, as to an answer. Checked with PostgreSQL 16 and psqlODBC on the build machine (`tools/odbc-test.sh`); the other kinds are read but not checked.

- `[database]` of `kind = "postgresql"`, `"sqlserver"`, `"sqlserver:V"`, `"mysql"` or `"db2"`, with `connect`, the default data source, or without it. It answers every statement, so `sql` and `other-sql` cannot be there; `plsql` and `session` are of Pro\*COBOL. Test `a_description_with_a_database_through_odbc_bcj1764777205979`.
- `CONNECT` in forms 1, 2, 5 and 6, with `AS` or `AT` names, `WITH NO PROMPT` and `RETURNING`; `CONNECT RESET`, `RESET CURRENT`, `RESET DEFAULT` and `RESET ALL` (bcj1764777205979). Tests `forms_of_connect_bcj1764777205979`, `connect_through_odbc_bcj1764777205979`.
  - A connection without a name is `DEFAULT`: "If db_name is omitted, DEFAULT is assumed". A second one of the same name is -19707, "Duplicate connection name"; `RESET` of none is -19702; a statement before any `CONNECT`, or "after all connections have been disconnected", is -19701 (hqm1742952528237).
  - -19701 is for every statement which needs a connection, also one which is not done through ODBC yet, and for `EXECUTE`, `DESCRIBE` and `OPEN` of a statement which is not prepared, as its `PREPARE` got -19701 too. The program goes on, so it has to check `SQLCODE` or have `WHENEVER SQLERROR`. `DISCONNECT` without a connection is -19702, as `RESET` is. Test `statements_without_a_connection_through_odbc_hqm1742952528237`.
  - Statements for which -19701 would be wrong or a guess do not need a connection: SQLCODE is 0 where they are done, with a connection or without. Tests `statements_which_need_no_connection_through_odbc_zao1742952516965`, `options_and_information_through_odbc_zao1742952516965_dvh1742952516867`.
    - `SET OPTION LOGINTIME` and `QUERYTIME`, a number of seconds, 0 for no limit, as a literal or a host variable, with `=` or without (SET OPTION, zao1742952516965). The other options are in the next items. `LOGINTIME` is `SQL_ATTR_LOGIN_TIMEOUT` of each `CONNECT` after it, `QUERYTIME` is `SQL_ATTR_QUERY_TIMEOUT` of each statement after it; a statement which takes longer gets the error of the driver, -10000. Without `SET OPTION LOGINTIME` a `CONNECT` waits the 10 seconds which the page gives as its default; a driver which does not take that goes on with its own time. A driver which does not take a time which the program set ("not supported by all ODBC drivers") ends the run with an error at the statement which needs it (psqlODBC takes both; test `set_option_not_taken_by_the_driver_zao1742952516965`).
    - `SET OPTION APPLICATION` and `HOST`, the name of the application and of the workstation "passed by OpenESQL to the data source when a CONNECT TO statement is executed", as a literal or a host variable with characters. Each `CONNECT` after it passes them with the keywords of the driver:
      - SQL Server: `APP` and `WSID`. Db2: `ClientApplName` and `ClientWrkStnName`. PostgreSQL: `application_name` in `pqopt` for `APPLICATION`.
      - PostgreSQL has none for `HOST`, and MySQL for neither: the `CONNECT` ends the run with an error which says so ("not supported by all ODBC drivers").
      - A connection string which has the keyword already is the point `USQ102`, refused at every level.
      - Tests `application_of_connect_through_odbc_zao1742952516965` (PostgreSQL), `application_and_host_of_set_option_zao1742952516965` (the keywords of each server).
    - `SET OPTION DATE`, `TIME`, `DATEDELIM`, `TIMEDELIM`, `TSTAMPSEP` and `DETECTDATE`: as without a database, see [SET OPTION of dates and times](#set-option-of-dates-and-times). Test `dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265`.
    - `SET :h = CURRENT CONNECTION` gives the name of the current connection as `CONNECT` writes it, `DEFAULT` for one without a name, and `SET :h = CURRENT DATABASE` `DB2`, `SQLSERVER`, `POSTGRESQL` or, for `kind = "mysql"`, `OTHER`; without a connection both give `NONE` (SET host_variable, dvh1742952516867). The host variable is `PIC X(n)` without an indicator. `SET :h = OPTION ...` is the point `USQ091`, refused at every level, as the page does not say what the host variable gets. Test `set_host_variable_to_option_through_odbc_dvh1742952516867`.
    - `SET TRACELEVEL` 0 to 6, `OFF` and `DEFAULT` (dkf1742952517148): no trace is written, as with the directive `TRACELEVEL`. 1 to 6, which ask for one, warn of it once in a run (`run.sql.not-done` in `run --json`), also in a compiled program, and also with the answers of a description. Tests `sql-tracelevel-mf` and `sql-tracelevel-answers-mf` (apps/cobaltite-cli/tests/compile), `traces_of_openesql_are_a_warning_of_run_dkf1742952517148`, `set_tracelevel_with_answers_dkf1742952517148`.
    - `GET HENV` (tmr1742952515452), whose handle is for calls of ODBC which the program makes itself, and `BIND CONNECTION`, which shares a connection of JDBC (oyt1742952487615 of Enterprise Developer 12.0), are refused.
  - `GET DIAGNOSTICS` tells of the last statement but `GET DIAGNOSTICS` itself, and "has no effect on the SQLCA or SQLSTATE, SQLCODE" (ykl1742952515265). The page gives it for Windows only; it is done on each platform. Tests `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`, `get_diagnostics_through_odbc_ykl1742952515265`.
    - `ROW_COUNT` is the rows which `INSERT`, `UPDATE` or `DELETE` changed, or `FETCH` returned.
    - `NUMBER`, and with `CONDITION n` `RETURNED_SQLCODE`, `DB2_RETURNED_SQLCODE`, `RETURNED_SQLSTATE` and `MESSAGE_TEXT`, are those of the records of the driver after an error or a warning; after a statement which ended well there is one record, 0 and `00000`. Its `MESSAGE_TEXT` is the point `USQ094`: refused by default, spaces with a warning at `unguaranteed`.
    - `ERRORMAP` maps each record of the driver as it maps the SQLCA, and `~` makes `MESSAGE_TEXT` spaces (SQL Error Mapping, rzl1742952189757).
    - `ROW_NUMBER`, `DB2_ROW_NUMBER` and `COLUMN_NUMBER` are the row and the column of the record: those of the driver (`SQL_DIAG_ROW_NUMBER`, `SQL_DIAG_COLUMN_NUMBER`), and for host tables, which are executed set by set, the element. A record which has none is the point `USQ101`: refused by default and at `measured`; `unguaranteed` gives the numbers of ODBC, -1 for none and -2 for not known, with a warning.
    - What the page leaves open, also `WHENEVER` after it for the condition which the statement before it met, is the point `USQ092` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)), refused at every level.
  - After `RESET` or `DISCONNECT` of the current connection while others are still open, no page says which one is then current, if any. A statement, and `RESET` or `DISCONNECT` of the current one, are then the point `USQ130`, refused until `SET CONNECTION` chooses one (below). `FETCH`, `CLOSE`, `GET NEXT RESULT SET` and `DESCRIBE CURSOR` go to the connection of their cursor, so they run for a cursor of a connection which is left.
  - `RESET` and `DISCONNECT` close all cursors of their connection, also those `WITH HOLD`. `FETCH` and `CLOSE` of one are refused, as after `COMMIT`; with `ANSI92ENTRY` `FETCH` gets -19519 and `24000` (pih1742952490398). Test `cursors_after_disconnect_through_odbc_iij1742952484981_bcj1764777205979_pih1742952490398`.
  - These pages give no SQLSTATE for -19701, -19702 and -19707, so a program ends where it looks at SQLSTATE after one. With `TESTSQLSTATE` the statement itself is refused.
  - The page gives two texts for each of -19701 and -19702, and not which one comes when. A program which looks at `SQLERRM` after one is the point `USQ059`: by default it ends there. At `unguaranteed` it gets "NULL connection name" for a statement without a connection and "Attempt to close non-existent connection" for `RESET` or `DISCONNECT` without one. Test `texts_of_minus_19701_and_19702_through_odbc_usq059`.
    - Each version gives both texts with "or": Visual COBOL 12.0 (hqm1742952528237), 3.0 and 5.0 to 10.0, Enterprise Developer 7.0 to 10.0, Server Express 2.0 to 5.1 ([evidence](../../evidence/sql.md)).
  - `RESET` or `DISCONNECT` of a connection with changes which no `COMMIT` or `ROLLBACK` ended is the point `USQ058`: neither `CONNECT` (bcj1764777205979) nor `DISCONNECT` (iij1742952484981) says whether they are committed or rolled back. By default it is refused before any connection ends; at `unguaranteed` the changes are rolled back, with its warning. Write `COMMIT` or `ROLLBACK` before it, or set `SQL(AUTOCOMMIT)`. What counts as a change is said under `COMMIT` below. Tests `connect_reset_with_changes_through_odbc_usq058`, `disconnect_with_changes_through_odbc_usq058_iij1742952484981_sbt1742952477048`, `disconnect_without_changes_through_odbc_iij1742952484981_fim1742952483467`, `disconnect_after_what_may_be_a_change_through_odbc_usq058_iij1742952484981`.
  - A data source in form 1 or 2 is a DSN, or a connection string when it has `=`. A user written as `name.password` or `name/password` gives the keywords `UID` (the name) and `PWD` (the password) of the connection string.
  - `CURRENT`, `DEFAULT` and `ALL` as names are refused: the page says that they "are invalid", but not what the program gets.
  - A `CONNECT` which the driver refuses is refused: the pages give -10000 for an error of the driver (fne1742952527671) and -19703, "Could not make connection" (hqm1742952528237), and not which one it gets.
  - With SQL Server a name of `AS` is also the database (bcj1764777205979), which is refused until it is checked against SQL Server.
  - `WITH PROMPT` is refused in every form before the program runs.
- `DISCONNECT` of a connection by its name, as a word, a literal or a host variable, of `CURRENT` (also without an operand), of `DEFAULT` or of `ALL` (iij1742952484981 of Enterprise Developer 12.0). It ends a connection as `CONNECT RESET` does, with the points above. Tests `disconnect_through_odbc_iij1742952484981_hqm1742952528237`, `disconnect_all_after_init_through_odbc_iij1742952484981_ibk1742952485065`, `operands_of_disconnect_through_odbc_iij1742952484981`.
  - A name needs no current connection. One of no connection is -19702, and the other connections stay as they are.
  - `DISCONNECT ALL SQL`, which the page does not have, and a host variable which is NULL are refused.
- `SET CONNECTION` with a name, `DEFAULT` or a host variable makes that connection the current one, where the statements after it go (SET CONNECTION, yfj1742952516683 of Visual COBOL 12.0, HRDBRHESQL0W of 11.0). It also chooses one after `RESET` or `DISCONNECT` of the current connection while others are open. Test `set_connection_through_odbc_yfj1742952516683`.
  - A name of no connection is the point `USQ072`: -19701 and -19702 are both for a program which "refers to a connection which does not exist", each with "Connection name not found" among its two texts, and no page says which one comes (hqm1742952528237). By default it is refused before anything runs; at `unguaranteed` it is -19701, "Connection name not found", with its warning, and the current connection stays as it was.
- `COMMIT [WORK]` and `ROLLBACK [WORK]`.
  - They are for the current connection and close its cursors, by the options above. The cursors of another connection stay open: `FETCH` of one gives its next row, after `SET CONNECTION` too, and not -19519 with `ANSI92ENTRY`. A program which has to end the reading there closes the cursor with `CLOSE`. Test `commit_at_another_connection_through_odbc_vky1742952484548_yfj1742952516683`.
  - Autocommit is off, as `NOAUTOCOMMIT` is the default (above). `AUTOCOMMIT`, `TRANSACTION=AUTO` and `ESQLVERSION=2.0` connect with autocommit on (`SQL_AUTOCOMMIT_ON`), so the driver commits each statement (HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K). Test `autocommit_through_odbc_hrdbrhsqlo06`.
  - Changes which no `COMMIT` or `ROLLBACK` ended when the run ends are rolled back. No page says what a normal end does, so this is the point `USQ055` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)): by default the run then ends with its error, at `unguaranteed` with its warning. Test `a_run_which_ends_in_a_transaction_through_odbc_usq055`.
  - What a transaction changed is what PostgreSQL says: it gives a transaction its id when it first writes or locks a row (`txid_current_if_assigned`). So an `UPDATE` or `DELETE` of no row and a query which only reads change nothing. A query which calls a function that writes, and `SELECT ... FOR UPDATE`, which only locks, both give the id, and PostgreSQL cannot be asked which of the two it was: the message then says that the statements "wrote or locked rows". Test `what_a_run_changed_through_odbc_usq055`.
  - The other kinds are not asked. There each statement after the last `COMMIT` or `ROLLBACK` may have changed rows: a query can call a function which writes, and an `UPDATE` or `DELETE` of no row can fire a trigger. Such a run is the point `USQ055` too, and the message says that the statements may have changed rows. Test `what_a_run_may_have_changed_through_odbc_usq055`.
  - With `kind = "mysql"` a definition commits by itself: MySQL commits what is open before it and, for most, again after it; `CREATE TABLE` and `DROP TABLE` with `TEMPORARY` do not ("Statements That Cause an Implicit Commit", 15.3.3 of the MySQL 8.4 Reference Manual). Test `definitions_commit_with_mysql_through_odbc_usq055`.
    - After a definition nothing is open, so a run which ends then is not the point `USQ055`.
    - A definition after statements which no `COMMIT` or `ROLLBACK` ended, written or dynamic, is refused before the driver executes it: whether a definition which fails committed them first is not followed yet.
    - `CREATE TEMPORARY TABLE` is not refused, and what was open stays open.
    - MySQL commits what is open "in the current session", and each connection is one: the check is of the current connection, which `SET CONNECTION` chooses and which sends nothing to the server. `OPEN` of a cursor, also one which scrolls, runs a query, which may have changed rows. A positioned `UPDATE` or `DELETE` changes the connection of its cursor, where it runs, not the current one. Test `mysql_definitions_on_the_paths_of_cursors_and_connections_usq055`.
  - A run which fails rolls back as well: the driver rolls back what is open when the run's session ends. Test `a_failed_run_rolls_back_through_odbc_ibk1742952485065`.
- `INSERT`, `UPDATE`, `DELETE`, `CREATE`, `DROP`, `ALTER`, `GRANT`, `REVOKE` and `TRUNCATE`, as written, with `?` for each host variable. `SQLERRD(3)` has the rows which `INSERT`, `UPDATE` and `DELETE` changed. One which changes no row, SQL_NO_DATA of ODBC, is 100 and `02000`: "No rows were processed" (hqm1742952528237). Test `sqlcode_of_the_driver_through_odbc_fne1742952527671`.
  - `FROM` of `UPDATE` and `DELETE`, `IS [NOT] DISTINCT FROM` and the table hint `WITH (...)` of SQL Server can have host variables in and beside them; the statement goes on as written. Tested with the answers of a description, in a run and in Java. UPDATE (HRDBRHESQL11) is passed to the driver, whose documents have the syntax. Test `host_variables_in_from_of_update_hrdbrhesql11`.
- Host tables of `INSERT`, a searched `UPDATE` or `DELETE`, `SELECT INTO` and `FETCH NEXT` (INSERT HRDBRHESQL0K, UPDATE HRDBRHESQL11, DELETE HRDBRHESQL0B, SELECT INTO HRDBRHESQL0T, FETCH HRDBRHESQL0I of Visual COBOL 11.0). Tests `host_tables_through_odbc_hrdbrhesql0k`, `fetch_into_host_tables_through_odbc_hrdbrhesql0i`. `EXECUTE` with tables is below.
  - `INSERT` and a searched `UPDATE` or `DELETE` are "executed once for each set of array elements". `SQLERRD(3)` has the total of the rows which they changed. SQL_NO_DATA of every set is 100.
  - `FOR :n` before the statement is "the maximum number of host array elements processed" (the same pages): it is for that many elements, and the statement goes to the driver without it. A `FOR` larger than the tables is for all their elements, in each statement which has `FOR`: the number of elements is the smallest of the dimensions of the tables and `FOR` (ホスト配列, BKDBDBHOSTU002 of 11.0). With 0 or less no rows are processed, for which no page gives the SQLCODE: the point `USQ103`, refused by default and at `measured`, 100 and `02000` with `SQLERRD(3)` 0 at `unguaranteed`. Both are as without a database. Tests `for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002`, `for_larger_than_the_tables_bkdbdbhostu002_hrdbrhesql0t`, `for_of_zero_or_less_bkdbdbhostu002_usq103`.
  - `SELECT INTO` fills the elements which it is for, the smaller of the size of the tables and `FOR`, when it finds as many rows; none is 100 and `02000` with `SQLERRD(3)` 0, and as many rows in `SQLERRD(3)` as it found. `SELECT` and `WITH ... SELECT` follow this rule, in a run, a compiled program, Java and a database through ODBC.
  - More rows than the elements: the tables get the first n rows, `SQLERRD(3)` is n, and the statement ends as its directives say (SELECT INTO, ahi1742952516498 of Visual COBOL 11.0 and 12.0; Host Arrays, lld1742952467952 of 12.0; dbhost.htm of Server Express 4.0 SP2; The SQLCA Data Structure, iaf1742952518103 of 12.0; ホスト配列, BKDBDBHOSTU002 of 11.0):

    | Directives | SQLCODE | SQLSTATE | SQLWARN4 |
    | --- | --- | --- | --- |
    | none, without `ANSI92ENTRY` | +1 | 21000 | W |
    | `CHECKSINGLETON` | -811 | 21000 | W |
    | `NOCHECKSINGLETON` | 0 | 00000 | space |
    | `ANSI92ENTRY`, without `CHECKSINGLETON` or `NOCHECKSINGLETON` | -1 | 21000 | W |

    `CHECKSINGLETON` wins over `ANSI92ENTRY`, and `NOCHECKSINGLETON` with `ANSI92ENTRY` stays 0 and `00000` (CHECKSINGLETON, HRDBRHSQLO0B; ANSI92ENTRY, HRDBRHSQLO05 of 11.0). An answer of the description which tells `sqlcode` keeps its ending and the first n rows; the rows after them are not looked at. `DIALECT=MAINFRAME` of the page is an option of Enterprise Developer, refused when `SQL(DIALECT=...)` is lowered (HRDBRHSQLO03), and not reached.
  - Fewer rows than the elements, but some: no page gives the SQLCODE. It is the point `USQ086` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)); at `unguaranteed` it is 0 and `00000`, with `SQLERRD(3)` the rows given and no warning. An answer of the description which tells `sqlcode` keeps its ending and runs at the default. 0 rows are 100 and `02000`.
  - `USQ085`, a `SELECT INTO` which finds more rows, is settled by the pages and retired: a project file or `--unspecified` which still sets it or its old name `unspecified.sql.openesql-select-into-tables-more-rows` stops before the run with `USQ085 is no longer a point, so remove this setting: ...` (with the name as written). Tests `select_into_host_tables_open_esql_ahi1742952516498`, `select_into_host_tables_directives_hrdbrhsqlo0b_hrdbrhsqlo05`, `select_into_host_tables_fewer_rows_usq086`, `select_into_host_tables_of_pro_cobol_unchanged_7_6`, `select_into_host_tables_in_check_lint_and_graph_ahi1742952516498`, `host_tables_through_odbc_hrdbrhesql0k`, `examples_of_host_tables_of_the_guide_ahi1742952516498`, `retired_usq085_setting_is_refused`, `sql-host-tables-mf`, `sql-host-tables-fewer-usq086-mf`.
cobol
            * refused: QTY is a number, QTY-TEXT is PIC X(10)
                 EXEC SQL SELECT QTY INTO :QTY-TEXT FROM STOCK END-EXEC
            * taken
                 EXEC SQL SELECT CAST(QTY AS VARCHAR(10)) INTO :QTY-TEXT
                     FROM STOCK END-EXEC
            * taken: QTY-NUM is PIC S9(9) COMP
                 EXEC SQL SELECT QTY INTO :QTY-NUM FROM STOCK END-EXEC
      ```

      For an output parameter of a routine use a numeric host variable.
  - A text longer than its `PIC X` host variable is cut: SQLCODE +1, as for every `SQLSTATE` of class 01 (fne1742952527671 of Visual COBOL 12.0), `SQLWARN1`, "data was truncated on output to a character host variable", and `SQLSTATE` `01004` (iaf1742952518103 of Visual COBOL 12.0; HRDBRHESQL15, HRDBRHESQL16 of 11.0). Test `texts_cut_through_odbc_iaf1742952518103`.
  - The points there, refused at every level, as they have no value ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)):
    - `USQ081`: such a text with an indicator, as no page says what the indicator gets.
    - `USQ082`: one which is not ASCII, as no page says how a character which does not fit whole is cut.
    - `USQ083`: a program which looks at `SQLERRMC` ends there, as the message for `01004` is the driver's, which is not asked.
    - `USQ084`: a cut besides another warning, such as `21000` of a `SELECT INTO` of two rows.
  - A binary column comes as `SQL_C_BINARY` and goes into `SQL TYPE BINARY(n)`, and with `PICXBINARY` into `PIC X(n)`, as it is: cut with `SQLWARN1`, +1 and `01004` when the host variable is smaller, filled with `X"00"` when it is larger (GUID-54084BF1). Without `PICXBINARY` a `PIC X` host variable is the point `USQ033` (GUID-4C913416). A cut with an indicator is the point `USQ081`. A binary column for a host variable which is neither is refused. Test `binary_columns_through_odbc_guid_54084bf1`.
  - A floating point column for a `COMP-1` or `COMP-2` host variable comes as `SQL_C_DOUBLE` and goes into it as it is, the nearest value of `COMP-1`. One beyond the largest value of `COMP-1` is the point `USQ088`, refused at every level: the host variable "must be compatible with the value assigned to it" (HRDBRHESQL0T), and no page says what happens when it is not.
  - Into other host variables a floating point column comes as the text of the driver, as the other numbers do: `REAL` 0.1 into `PIC V9(9)` is .1. Test `floating_point_through_odbc_uie1742952528511`.
- Dynamic SQL with host variables: `PREPARE` is SQLPrepare of the text, `EXECUTE` puts the host variables of `USING` in place of its parameter markers, `EXECUTE IMMEDIATE` executes a text without parameters, and the cursor of a prepared query is opened with the host variables of `USING` (PREPARE jmt1742952515913, EXECUTE xhp1742952515067, EXECUTE IMMEDIATE ezh1742952515167, OPEN xth1742952515813 of Visual COBOL 12.0). Test `dynamic_sql_through_odbc_jmt1742952515913`.
  - The text goes to the driver as it is, so the driver decides whether an error comes at `PREPARE` or at `EXECUTE`; `SQLERRD(3)` and the end of a transaction are as for the statement written in the program. As there, only queries, the statements which go as written and calls of stored procedures are done; the others are refused before the driver.
  - A result set of `EXECUTE IMMEDIATE` is discarded: "If any rows are returned, SQLCODE is set to +1" (ezh1742952515167). One of no row returns no rows, so it is 0. The page gives no SQLSTATE for the +1, and whether rows come is known only after the statement ran, so a program ends where it looks at SQLSTATE after a +1. With `TESTSQLSTATE`, where the statement goes by SQLSTATE, it is refused before the driver executes a statement which returns a result set (`EXECUTE IMMEDIATE` is prepared first to know it).
  - An empty text is -19957, "Statement text not found or empty" (hqm1742952528237).
  - After `CONNECT RESET` or `DISCONNECT` of its connection `EXECUTE` of a statement is the point `USQ131`, which is always refused: prepare it again. Test `prepared_before_disconnect_through_odbc_usq131_iij1742952484981`.
  - `EXECUTE` of a statement which returns a result set is the point `USQ063`: the pages say only that it cannot be done. By default it is refused before the driver executes it; at `unguaranteed` the result set is discarded as by `EXECUTE IMMEDIATE`. Test `execute_of_a_query_through_odbc_usq063`.
  - What the pages say a dynamic statement cannot have is the point `USQ064`: `SELECT INTO`, a host variable or a comment in the text of `PREPARE`, `SELECT INTO`, a host variable or a parameter marker in that of `EXECUTE IMMEDIATE`, and `USING` with another number of host variables than parameter markers. By default it is refused before the driver is asked; at `unguaranteed` it goes to the driver as it is. Test `dynamic_sql_through_odbc_usq064`.
  - A prepared statement belongs to the connection of `PREPARE`. `EXECUTE`, or `OPEN` of its cursor, while another connection is current is the point `USQ065`, refused at every level, as no page says at which of the two it runs. Test `prepared_at_another_connection_through_odbc_usq065`.
  - A call of a stored procedure is written in braces: "The whole call statement must be enclosed in braces" (CALL Statements, cdz1742952471651 of Visual COBOL 12.0). `IN`, `INPUT`, `OUT`, `OUTPUT` and `INOUT` after a parameter marker are as after a host variable of a static `CALL`. Test `calls_in_dynamic_sql_through_odbc_cdz1742952471651`.

      ```cobol
      MOVE '{call GETPRICE(?, ? out)}' TO STMT.
      EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
      EXEC SQL EXECUTE S1 USING :ITEM-NO, :PRICE-OF END-EXEC.
      IF SQLCODE = 0 DISPLAY 'PRICE ' PRICE-OF.
      ```

    - The first marker of `{? = call F(?)}` gets the result of a function. What only comes back is not read, and NULL needs an indicator. One item can stand for two markers, each with an indicator of its own, as in `USING :N:IA, :N:IB`; so it can in a static `CALL`. Test `one_item_for_two_parameters_through_odbc_cdz1742952471651_iaq1742951816041`.
    - The text for the server is made of the parameters and their values, so `PREPARE` sends nothing: a stored procedure which is not there, or takes other parameters, is an error at `EXECUTE` or `OPEN`. Look at SQLCODE there, not only after `PREPARE`.
    - With tables in `USING` it is executed for each of their rows, or as many as `FOR` says. Test `calls_in_dynamic_sql_with_tables_through_odbc_cdz1742952471651`.
    - A cursor of a prepared call can be declared `SCROLL ... FOR READ ONLY`, as in the example of the vendor (esh1742952471732), but only `FETCH NEXT` is done, as the result sets are "forward only read only" (yiw1742952217328). `CLOSE` gives what comes back into the host variables which `OPEN ... USING` had. Test `cursors_of_calls_in_dynamic_sql_through_odbc_esh1742952471732_hrdbrhesql0l`.
    - `EXECUTE IMMEDIATE` runs a call without markers and discards its result set, as above. It discards OUT and INOUT parameters and the result of a function too: PostgreSQL gives them as a row, but they are no result set, so SQLCODE is 0 and not +1. Where two functions fit the call and only one returns a set, it is refused: prepare the call and declare a cursor for it. Test `execute_immediate_discards_parameters_through_odbc_ezh1742952515167`. `EXECUTE` of a call which gives a result set is the point `USQ112`, as a static `CALL` is: declare a cursor for it. Test `result_sets_of_calls_in_dynamic_sql_through_odbc_ezh1742952515167_usq112`.
    - Refused, at every level of `USQ064` too: a `CALL` without the braces, a host variable in its text, a parameter marker in `EXECUTE IMMEDIATE`, and another number of host variables than markers. Not yet: a comment in the text, `DESCRIBE` and `PREPARE INTO` of a call. Test `refused_calls_in_dynamic_sql_through_odbc_cdz1742952471651`.
  - `DESCRIBE` and `PREPARE INTO` put into the SQLDA what SQLDescribeCol of the prepared statement gives: SQLD the number of columns (0 for a statement which is not a query), and for each SQLTYPE, SQLLEN and SQLNAME, the column number for one without a name (DESCRIBE HRDBRHESQL0C, SQLDA HRDBRHESQL18, BKDBDBDATAS019, BKDBDBDATAS022 of Visual COBOL 11.0). Tests `describe_through_odbc_hrdbrhesql0c`, `sqlvars_of_odbc_types_hrdbrhesql18`.
    - `TINYINT`, `SMALLINT` and `INTEGER` are 502, 500 and 496 with SQLLEN 1, 2 and 4 (COMP-5); `NUMERIC` and `DECIMAL` are 484 with the precision in the first byte of SQLLEN and the scale in the second (COMP-3); `CHAR` is 452, `VARCHAR` 452 (`DESCRIBEVARCHARPICX`, the default) or 448 (`DESCRIBEVARCHAR49`), with the length of the column. A column which can be NULL has the odd SQLTYPE.
    - A date, a time and a timestamp are 386, 390 and 394 with `DESCRIBEDTREC` (also given by `BEHAVIOR=ANSI` or `UNOPTIMIZED`), and 384, 388 and 392 with `DESCRIBEDTCHAR` (also given by `BEHAVIOR=OPTIMIZED` or `MAINFRAME`). Without any of them the pages disagree: the point `USQ075`, refused by default, records at `unguaranteed`. An explicit `DESCRIBEDTCHAR` or `DESCRIBEDTREC`, before `BEHAVIOR` or after it, wins: `DESCRIBEDTREC` overrides `BEHAVIOR=OPTIMIZED` (GUID-D9FDAD96), and only `OPTIMIZED` sets `DESCRIBEDTCHAR` (GUID-158F8CE2).
    - What the pages leave open is the point `USQ074`, refused by default before the SQLDA is touched: SQLLEN of `BIGINT` (the page gives "1, 2, 4, or 18"), of a date, a time and a timestamp, floating-point and long columns, columns which the driver gives as Unicode, and a column whose nullability is not known. At `unguaranteed` the SQLTYPE of the same name (ESQL-BIGINT 492 and the others) is taken. Test `describe_through_odbc_usq074_usq075`.
    - Binary columns and the other types of ODBC (`BIT`, `GUID`, intervals) are refused.
  - `DESCRIBE CURSOR` puts what SQLDescribeCol of the open cursor gives into the SQLDA, by the same rules (elf1742952514882 of Enterprise Developer 12.0). It goes to the connection of the cursor, also when another one is current, and moves nothing: the next `FETCH` gives its row. After `GET NEXT RESULT SET` it describes that result set. Test `describe_cursor_through_odbc_elf1742952514882_hrdbrhesql18`.
    - A cursor which is not open is refused, with `ANSI92ENTRY` too, as the page gives no SQLCODE for it. With AUTOCOMMIT every `DESCRIBE CURSOR` is refused, as `FETCH` is: the commit after `OPEN` may have closed the cursor. Use `SQL(NOAUTOCOMMIT)`, the default. Test `describe_cursor_which_is_not_open_through_odbc_elf1742952514882_bcj1764777205979_hrdbrhsqlo06`.
    - A `NUMERIC` of PostgreSQL without a declared precision, such as `X NUMERIC`, `X + 0` or `SUM(D)`, is part of the point `USQ074`: SQLLEN has the precision and the scale of the result (BKDBDBDATAS022), and the driver gives its default, 28 and 6, or that of the rows read so far. By default it is refused; at `unguaranteed` the program gets what the driver gives at that moment. A `CAST` in the query settles it: `SELECT CAST(X AS NUMERIC(9,3)) ...`. `DESCRIBE` of a statement gives the default of the driver without a point. Test `describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022`.
    - A declared precision is described, up to 255. With `Parse=1` in the connection string, or for a cursor with a concurrency, the driver does not tell a declared precision of 28 from its default: both are the point then, and a `CAST` to a precision below 28 settles it.
    - Refused: a cursor which has no result set left. Not yet: the cursor of a stored procedure whose `OUT` parameters PostgreSQL gives as its row.
  - `DESCRIBE SELECT LIST FOR` is `DESCRIBE`, its default form. `DESCRIBE BIND VARIABLES FOR` puts the input parameters instead, as SQLDescribeParam gives them: SQLD their number (0 for a statement which has none), SQLTYPE and SQLLEN of each as for a column (DESCRIBE HRDBRHESQL0C, BKDBDBDATAS019). Tests `describe_bind_variables_through_odbc_hrdbrhesql0c`, `describe_select_list_and_bind_variables_hrdbrhesql0c`.
    - No page gives SQLNAME of a parameter (HRDBRHESQL18 names only columns). It is left open with the rest of the point `USQ074`: refused by default before the SQLDA is touched, at `unguaranteed` the position of the parameter, as for a derived column.
    - Without a database through ODBC, `DESCRIBE BIND VARIABLES FOR` is refused when it runs: the answers of a description of the input describe columns, not parameters.
    - Both `DESCRIBE` and `USING DESCRIPTOR` write and read the precision and the scale of `DECIMAL` as the two bytes of SQLLEN, so a COMP-5 SQLLEN works as a BINARY one does (test `describe_with_a_comp5_sqlda_hrdbrhesql18`).
  - `FETCH`, `EXECUTE` and `OPEN` `USING DESCRIPTOR` (and `FETCH INTO DESCRIPTOR`) take the host variables at SQLDATA and the indicators at SQLIND, by the SQLTYPE and SQLLEN which the program set, as without a database (BKDBDBDATAS020, BKDBDBDATAS021), and in [the same order of bytes](#sqlda-order-of-bytes): 492 goes as BIGINT for a COMP-5 item, and as numeric with 8192 for a COMP one. Test `describe_through_odbc_hrdbrhesql0c`.
- Refused before the driver is asked: an unsigned packed decimal host variable (uie1742952528511); `ALLOWNULLCHAR` with `kind = "postgresql"` (HRDBRHSQLO04); `AT`; a statement of Pro\*COBOL, which needs `kind = "oracle"`, and one of neither OpenESQL nor Pro\*COBOL; OpenESQL with `kind = "oracle"`. Test `open_esql_through_odbc_without_a_driver_bcj1764777205979`.
- `INIT=S` and `INIT=X` are refused for every run (test `other_options_of_open_esql`).
- Not yet, and refused: host tables of statements other than `INSERT`, a searched `UPDATE` or `DELETE`, `SELECT INTO`, `FETCH NEXT`, `CALL` and `EXECUTE` of a prepared `INSERT`, `UPDATE`, `DELETE` or call, `FETCH` other than `NEXT`, `PRIOR`, `FIRST` and `LAST`, `AT`, the statements of OpenESQL which are not SQL (such as `BEGIN TRAN`, `QUERY ODBC`), the rest of the table of host variables, and the Java translation, which refuses the ODBC kinds of `[database]` as not there yet (test `java_refuses_openesql_through_odbc_bcj1764777205979`). Those after `CONNECT` are refused before the driver runs them (test `not_done_through_odbc_yet_hrdbrhsqlo0b`).
  - The point `USQ087`: an error of the driver for one set of several, after the sets before it ran. OpenESQL binds the tables as arrays (`PARAMARRAY`, its default, HRDBRHSQLO0V), so the driver decides whether the other sets run, and no page gives SQLCODE and `SQLERRD(3)` then. It is refused at every level.
  - `SQLERRD(3)` of `DELETE` is "the number of rows affected" (iaf1742952518103 of Visual COBOL 12.0), as its own page does not say it.
  - `FETCH NEXT` (the only `FETCH` which takes tables) gets the next rows one by one, as many as the elements which it is for. `SQLERRD(3)` has "the number of rows actually fetched" by it, not those of the `FETCH` statements before. None is 100 and `02000`, and the tables keep what they had. A warning which the driver gives with the end of the rows is not read, and no program can see it, as the points `USQ089` and `USQ092` refuse what would show it.
  - The point `USQ089`: some rows, but fewer than the elements, at the end of the rows or by an error of the driver after some rows. It is refused at every level, before the tables get anything.
  - `EXECUTE` of a prepared `INSERT`, `UPDATE` or `DELETE` with tables in `USING` is executed once for each set of their elements, as many as the tables have or as `FOR` says, "the maximum number of host array elements processed" (EXECUTE, xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G of 11.0). Host arrays perform "multiple CALL, EXECUTE, INSERT, or UPDATE operations" with one statement (ホスト配列, BKDBDBHOSTU002 of 11.0). `SQLERRD(3)`, 100 and the point `USQ087` are as for the statements written in the program; one set which fails is the error of the driver. Test `execute_with_host_tables_through_odbc_xhp1742952515067`.
  - Refused before the driver is asked: tables in `USING` of `EXECUTE` of a prepared statement with a result set or of one other than `INSERT`, `UPDATE` or `DELETE`, and the host tables of other statements. Those of `CALL` are below.
- `CALL` (iaq1742951816041 of Visual COBOL 12.0) and `EXECSP` (gmc1742952483983) go to the driver as `{? = call name(...)}`, the escape sequence of ODBC; to PostgreSQL they go as SQL. Tests `calls_through_odbc_iaq1742951816041`, `calls_of_stored_procedures_iaq1742951816041_gmc1742952483983`.
  - PostgreSQL gets `CALL name(...)` for a procedure, with NULL for each parameter which only comes back, and `SELECT * FROM name(...)` for a function. psqlODBC takes the escape sequence for a function only: a procedure fails with 42809. Whether the name is that of a procedure, and its parameters, are looked up in `pg_proc` before each call.
  - Where only one routine fits the call, by the number and the names of the parameters, two things follow. A number is cast to the type of its parameter, as PostgreSQL does not find a routine with `INTEGER` for a `numeric` (42883); PostgreSQL rounds one with decimals, 2.5 to 3 for an `INTEGER`. What comes back has to be the same in the call and in the routine; else the call is refused before it runs (below). Tests `numbers_for_routines_of_postgresql_through_odbc_iaq1742951816041`, `calls_and_routines_of_postgresql_iaq1742951816041`.
  - With several routines which fit, procedures and functions alike, the one which PostgreSQL chooses by the types is called ("Function Type Resolution", 10.3 of its documentation). What comes back is compared with that one before the call, so that `CALL P(:X, :Y OUT)` does not put the value of an `INOUT` first parameter into `Y`. Tests `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`, `routines_which_postgresql_chooses_iaq1742951816041_uie1742952528511`.
- Beside another routine of the name, also one of another number of parameters, the values are cast to the types of the called routine, so that no other one runs. A value which the parameter does not take by itself is not cast: `CALL P(4.5)` with `P(INTEGER)` stays the error of PostgreSQL, 42883. Test `routines_not_known_before_the_call_through_odbc_iaq1742951816041`.
- A number has the type which the pages have for its host variable: `PIC S9(4)` with `COMP`, `COMP-5` or `BINARY` is `SMALLINT` (jaa1742952539433), `PIC S9(9)` with these `INTEGER` (kpz1742952539497), `PIC S9(18) COMP-5` `BIGINT` (ocn1742952539566; the first two and `COMP-3` also uie1742952528511). `COMP-X` and `PIC X(n) COMP-5` are as these of 2, 4 and 8 bytes. The pages list no `PIC S9(7) COMP-5`; that it is `INTEGER` is concluded here from "a 4-byte integer", and so for the other pictures of 2, 4 and 8 bytes, as `PIC S9(6) COMP-5` with `IBMCOMP`. So `PIC S9(9) COMP-5` finds `P(INTEGER)` beside `P(NUMERIC)`, and `PIC S9(9) COMP-3` finds `P(NUMERIC)`. Test `integers_for_routines_of_postgresql_through_odbc_uie1742952528511_jaa1742952539433_kpz1742952539497_ocn1742952539566`.
- Every other number is `numeric`, as the driver sends it, also `PIC S9(18) COMP`, which is on none of these pages, `PIC S9(18) COMP-3`, which they have for `BIGINT` and for `DECIMAL`, and one of 1, 3, 5, 6 or 7 bytes, as `PIC S9(6) COMP-5` without `IBMCOMP`. So is one whose integer type does not tell the routine: `PIC S9(4) COMP-5` finds `P(NUMERIC)` beside `P(INTEGER)`. Only where no routine takes that, a number without decimals has the integer type of its digits: `PIC S9(9) COMP-3` finds `P(INTEGER)` beside `P(TEXT)`. `PIC S9(4)` finds neither of `P(INTEGER)` and `P(BIGINT)`, which are as good for a `SMALLINT`.
- Where the choice is not known before the call (an expression as a parameter, a pseudo-type such as `anyelement`, routines of the same types in two schemas, bytes for a text), PostgreSQL chooses, and the names of the columns of the row tell the routine: those of its parameters, or the name of the function for its result. psqlODBC gives them once the statement is prepared (SQLPrepare, SQLDescribeCol), before the routine runs. Test `routines_not_known_before_the_call_through_odbc_iaq1742951816041`. An only one without `VARIADIC` is called where the types do not tell it, but not with an expression. The call is refused before it runs where no routine agrees with it, also where one of several takes the values which are sent but has nothing for an `OUT` (the only routine of a name gives its result or the columns of its `TABLE` to the `OUT` ones), and where the columns tell one which does not agree, or do not tell which.
- Where PostgreSQL finds none, its error is that of the statement, also for a number inside an expression: `F(:H)` with `F(INTEGER)` is 42883.
  - `VARIADIC` takes one value or more, by their places only, or none where it has a default. `pg_temp.name` is a routine of the session. A function which returns `void` gives no result set, so it needs no cursor. Test `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`.
  - `OUT` and `INOUT` are each accepted for the other, as in the example of the page of `CALL`; with `OUT` the procedure gets NULL. A parameter which is `OUT` in the database gets NULL also with `INOUT` in the call, as PostgreSQL does not give the procedure its value ("CALL"): the spaces of a `PIC X` need not be a `DATE`. `IN`, no word or a literal for a parameter which comes back is refused, and so is `OUT` or `INOUT` for one which does not. A cursor may only send an `INOUT` parameter: its row is then the result set. `OUT` and `OUTPUT` of `EXECSP` (gmc1742952483983) are those of `CALL`, also for an `INOUT` parameter: the pages give both statements the same words for the directions (`dbesql.htm` of Net Express 5.1, BKDBDBESQL of Enterprise Developer 2.2 Update 2). Test `directions_of_parameters_of_postgresql_through_odbc_iaq1742951816041_gmc1742952483983`.
  - What comes back is the row which PostgreSQL gives, by the order in which the procedure declares the parameters, or by their names. A row which does not have one column for each such host variable is refused, after the call where only its row shows that. A result besides a parameter which comes back is refused before the call, as no function of PostgreSQL has both. Tests `calls_of_postgresql_through_odbc_iaq1742951816041`, `calls_for_postgresql_iaq1742951816041`.
  - A parameter is sent (`IN`, `INPUT`, or no word), comes back (`OUT`, `OUTPUT`), or both (`INOUT`). What only comes back, and the result, is not read before the call. NULL comes by the indicator; without one it is refused.
  - A literal is sent as it is written. A parameter by its name is `name => ?` for PostgreSQL, and refused for the other servers, where it is not checked. `WITH RECOMPILE` is ignored.
  - Refused: a parameter which is left out, a direction after a literal, `DECLARE CURSOR` as a parameter, a procedure whose name is in a host variable, and text after the parameters through ODBC (`CALL P (1) FOO`, `CALL P WITH FOO`, `EXECSP P (:N) FOO`): `CALL with something after its parameters` or `EXECSP with something after its parameters`.
  - **Who is affected**: programs of OpenESQL with `CALL P WITH FOO` or `EXECSP P (:N) FOO` through ODBC. On older builds they ran, the driver got `{call P WITH FOO()}` or `{call P((?) FOO)}` and its SQLCODE error; now they stop before the driver with `not supported with a database through ODBC yet: CALL with something after its parameters (iaq1742951816041 of Visual COBOL 12.0)` or `not supported with a database through ODBC yet: EXECSP with something after its parameters (gmc1742952483983 of Visual COBOL 12.0)`. Correct the word or leave it out. With an answer in the description of the input, not through ODBC, the statement still goes as text (OES-102).
  - With host tables the procedure is called once for each set of their elements, as many as `FOR` says (yiw1742952217328). An error for one of several is the point `USQ087`. Test `calls_with_host_tables_through_odbc_yiw1742952217328`.
- A result set of a stored procedure needs a cursor for its call, "forward only read only" (yiw1742952217328). Test `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`.
  - `GET NEXT RESULT SET` makes the next one available, also of a cursor of several queries, and gives 100 and `02000` when there is none (qez1742952484255). The count of rows of a statement between them is no result set and is passed over. Of a cursor which is not open it is refused.
  - `CLOSE` gives the result and the parameters which come back, not `OPEN` (OPEN, HRDBRHESQL0L of 11.0).
- With PostgreSQL that is the row of the call, which `FETCH` can read too. A function which gives other than one row for them is the point `USQ114`, refused at `CLOSE`. A row with other columns than the host variables is refused for that. Test `close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`.
- With `AUTOCOMMIT` such a `CLOSE` is refused, as that of every cursor: the commit after `OPEN` may have closed it. Test `changes_of_procedures_through_odbc_hrdbrhsqlo06`.
  - A result set for a `CALL` without a cursor is the point `USQ112`. With PostgreSQL that is also a function which is called without a host variable for its result, but for one which returns `void`, and one with it which gives other than one row.
  - A refusal after the procedure ran says what becomes of its changes: they stay with `AUTOCOMMIT`, as "each SQL statement is treated as a separate transaction" (HRDBRHSQLO06), and are rolled back without it. `AUTOCOMMIT` is not switched off for the call, so a procedure of PostgreSQL which commits itself runs with it. Test `changes_of_procedures_through_odbc_hrdbrhsqlo06`.
  - A date, a time or a timestamp which comes back goes into a `PIC X` host variable as that of a column does, by `DATE`, `TIME` and `TSTAMPSEP` (GUID-E8BBD698). For another host variable, or a shorter one, it is refused after the call. Test `dates_from_routines_through_odbc_guid_e8bbd698_iaq1742951816041`.
  - A binary value which comes back is treated as a binary column: a group of two items at level 49 and `VARBINARY` get its bytes, and a `PIC X` without `PICXBINARY` is the point `USQ033`. With PostgreSQL the row which it gives tells the type. With another server `SQLDescribeParam` tells it, and where that is not known a `PIC X` or level-49 parameter which comes back is refused before the procedure runs, as the driver may give the bytes as hexadecimal digits; so with `kind = "mysql"`, for which no driver is checked. Test `binary_parameters_through_odbc_tvg1742952540748_guid_4c913416`.
  - A cursor of a call with a scroll option other than `FORWARD`, a concurrency other than read only or a sensitivity is refused.
  - A host table in `USING` of `OPEN` is the point `USQ090`, refused at every level when the program is lowered, with a database or without: the page of host arrays does not name `OPEN`, and `OPEN` has no `FOR` (xth1742952515813 of 12.0). Test `host_tables_in_open_of_open_esql_usq090`.
- `SELECT INTO`: one row; none is 100; more than one keeps the first, with the rules of `CHECKSINGLETON` above (HRDBRHSQLO0B). Only the first row goes into the host variables; the second only tells that there are more. With `CHECKSINGLETON` or `ANSI92ENTRY` a single-row `SELECT INTO` with more than one row is refused, as the pages do not say what the host variables get. Tests `select_into_and_cursors_through_odbc_hrdbrhsqlo0b`, `not_done_through_odbc_yet_hrdbrhsqlo0b`.
- `DECLARE CURSOR` of a query, `OPEN`, `FETCH` (one row) and `CLOSE`. After the last row `FETCH` is 100 (HRDBRHESQL0I).
  - `OPEN` of a cursor which is open, where it is an error (with `ANSI92ENTRY` or `CHECKDUPCURSOR`, see above), gives it before the database runs the query. Test `open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`.
  - `OPEN` asks the driver for the type, the concurrency and the sensitivity of the cursor before its query runs, and gives it the cursor name of the COBOL cursor. Tests `scrollable_cursors_through_odbc_wyi1742952484157`, `cursors_through_odbc_by_behavior_hrdbrhsqlo08`.
- The type is the scroll option of `DECLARE CURSOR` (`KEYSET`, `DYNAMIC`, `STATIC`, `FORWARD`), the cursor types of ODBC of those names (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0).
- Without one, `BEHAVIOR` decides: an updatable cursor gets `UPD_CURSOR`, by default `KEYSET`, or `DYNAMIC` with SQL Server; a read only one gets `RO_CURSOR`, by default `FORWARD` (HRDBRHSQLO08, BKDBDBESQL08F004, BKDBDBESQL08F006: "standard ODBC types"). With `kind = "sqlserver"` a read only cursor without `RO_CURSOR` is refused: its default is "FORWARD or IC_FH" (HRDBRHSQLO08), `IC_FH` becomes `FORWARD` on a connection with MARS (BKDBDBESQL08F004), and the description of the input does not tell whether the connection has MARS.
- A cursor of a prepared statement (`DECLARE C CURSOR FOR S1`) takes its updatability at `OPEN` from the text of `PREPARE`, by the same rules as the query of a static `DECLARE CURSOR`: `FOR UPDATE` in it with `UPD_CURSOR` and `UPD_CONCURRENCY` behaves as it does in a static one. Test `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`.
- The concurrency is that of `DECLARE CURSOR`, else, for an updatable cursor, `UPD_CONCURRENCY`, by default `LOCK` (BKDBDBESQL08F005); `LOCK` is `SQL_CONCUR_LOCK`, `OPTCC` `SQL_CONCUR_ROWVER`, `OPTCCVAL` `SQL_CONCUR_VALUES`. `OPTIMISTIC` "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver": the one which the driver has for that cursor type. A read only cursor keeps `SQL_CONCUR_READ_ONLY`.
- `SENSITIVE` and `INSENSITIVE` are `SQL_ATTR_CURSOR_SENSITIVITY`.
- `FETCH NEXT`, `PRIOR`, `FIRST` and `LAST` of a cursor which scrolls go there by `SQLFetchScroll`. Where there is no row, "SQLCODE is set to 100 and SQLSTATE is set to 02000" (FETCH, wyi1742952484157 of 12.0, HRDBRHESQL0I of 11.0).
- A driver which does not take one of these, or takes another value (`01S02`), is refused before the query runs, as the pages do not say what OpenESQL does then. psqlODBC takes `STATIC` and `KEYSET` and the concurrency `OPTCC`; it gives another type for `DYNAMIC` and another concurrency for `LOCK` and `OPTCCVAL`, and it takes no sensitivity (`HYC00`). So with PostgreSQL a cursor `FOR UPDATE` with the default `LOCK` is refused. Each attribute is read back after it is set, and one which the driver does not keep as set is refused as well (unit test `attributes_read_back_through_odbc_vrs1742952484075`). A warning of the driver when the query runs is that of `OPEN`: psqlODBC gives `01S02` ("cursor updatability changed") for `OPTCC` with `KEYSET` or `FORWARD`, so `OPEN` is SQLCODE 1. Test `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`.
- `SCROLL`, and `OPTIMISTIC`, where the driver supports more than one of the options they pick from (psqlODBC has `KEYSET` and `STATIC`) are the point `USQ079`, as no page says which one OpenESQL picks. By default the cursor is refused before the query runs; at `unguaranteed` it takes, with the warning of the point, the first which the driver supports of `KEYSET`, `STATIC` and `DYNAMIC`, and `OPTCC` before `OPTCCVAL`. Tests `scrollable_cursors_through_odbc_wyi1742952484157`, `scroll_and_optimistic_options_through_odbc_vrs1742952484075`.
- Also refused before the query runs: `SCROLL` and `OPTIMISTIC` where the driver supports none of those options; what `BEHAVIOR=UNOPTIMIZED` makes scroll, as its type depends on whether the driver has `DYNAMIC` (HRDBRHESQL0Y); a concurrency other than `READ ONLY` in a `DECLARE CURSOR` without a scroll option, as no page says whether `UPD_CURSOR` then chooses its type; `FASTFORWARD`, `RO_CURSOR=FF` and `IC_FH`, which are of SQL Server; and `FETCH` other than those four, which the page of FETCH does not have.
- An open cursor stays at the connection where it was opened: `FETCH` "automatically switches to the connection associated with the DECLARE CURSOR statement if different than the current connection, but only for the duration of the statement" (wyi1742952484157), and `CLOSE` closes the statement of ODBC of that connection.
  - A positioned `UPDATE` or `DELETE`, `WHERE CURRENT OF` a cursor, goes to the driver as written, at the connection of the cursor for that statement only (UPDATE (Positioned) bmh1742952517431, DELETE (Positioned) fut1742952514698 of Visual COBOL 12.0). Test `positioned_update_through_odbc_bmh1742952517431`. `CURRENT OF` inside a literal does not make a statement positioned.
- OpenESQL "sets ODBC cursor names to be the same as COBOL cursor names to facilitate positioned update and delete" (the same pages). With `CURSORCASE` that is the name as written; with `NOCURSORCASE`, the default, a name written in upper case.
- Whether the driver takes it is the driver's matter ("Not all drivers provide support for positioned update"), and its error is that of the statement. psqlODBC does it only with `UseDeclareFetch` in the connection string; PostgreSQL then folds an unquoted name to lower case, so `WHERE CURRENT OF C1` is `34000`, while `c1` with `CURSORCASE` works.
- Refused before the driver runs it: a cursor which is not open, as the pages give no SQLCODE for it; and a cursor written in lower case with `NOCURSORCASE`, as no page says whether its cursor name of ODBC is then the name as written or in upper case.
- In dynamic SQL a positioned statement goes to the current connection as written, when it is executed: `PREPARE` can come before `OPEN`, and one `EXECUTE` after each `FETCH` changes its row. The driver finds the cursor by its name. No page says of dynamic SQL that the connection switches to that of the cursor, so set it with `SET CONNECTION` before. A cursor which is not open there is the error of the driver, SQLCODE -10000, with `34000` from PostgreSQL, or `24000` after `COMMIT`; the driver of another server may still take the statement after `COMMIT`. As for the static statement, psqlODBC finds the cursor only with `UseDeclareFetch` in the connection string, `CURSORCASE` and a name in lower case; without one of them it is `34000` too. Host tables in `USING` are refused: "You cannot use host arrays with positioned update". Test `positioned_in_dynamic_sql_through_odbc_bmh1742952517431_fut1742952514698`.
- SQLCODE and SQLSTATE come from the diagnostics of the driver as said above: `01` is 1, another class -10000, `IM` refused (test `sqlcode_of_sqlstate_fne1742952527671`). The message goes to `SQLERRMC` and `MFSQLMESSAGETEXT`.
  - An error is -10000 with "The first error message returned by the ODBC call SQLError" (hqm1742952528237): the first record of an error gives the message and SQLSTATE, past warnings before it. Records with no error are refused. Test `first_error_message_of_sqlerror_hqm1742952528237`.
  - An error without a diagnostic record is -10000, "Unable to retrieve ODBC error", with no SQLSTATE.
  - A warning of `SELECT INTO` is 1 with its SQLSTATE, and the row goes into the host variables. psqlODBC gives a warning which a function raises as `01000`. Test `warnings_of_select_into_through_odbc_fne1742952527671`.
- Host variables go to the driver as text, NULL by its indicator. `COMP-1` goes as `SQL_REAL`, `COMP-2` as `SQL_DOUBLE` and `SQL TYPE BINARY(n)` as `SQL_BINARY` with all of its bytes, each as it is (uie1742952528511 of Visual COBOL 12.0; GUID-54084BF1 of 11.0: "OpenESQL does no data conversion"). Tests `floating_point_through_odbc_uie1742952528511`, `binary_columns_through_odbc_guid_54084bf1`.
  - `COMP-1` and `COMP-2` in the hexadecimal format of the mainframe (the rules of IBM, without those of Micro Focus) go as `SQL_DOUBLE`, the nearest double to their value: 0.1 in `COMP-1` is 0.10000002384185791015625. Test `hexadecimal_floating_point_through_odbc_uie1742952528511`.
  - `SQL TYPE VARBINARY(n)` (a level 49 length in `S9(4) COMP-5` and a level 49 value, GUID-B5BE97B5) goes as `SQL_VARBINARY`, `SQL TYPE LONG-VARBINARY(n)` (a length in `S9(9) COMP-5`, GUID-03F56450) as `SQL_LONGVARBINARY`, with the bytes its length counts. Into them a column comes as its bytes, without conversion, the length set and the rest of the value filled with x"00": a longer column is cut to the value with `SQLWARN1` and SQLSTATE 01004, and a longer answer in a description of the input is an error (tvg1742952540748 of 12.0: "OpenESQL does not perform data conversion", the larger field "padded with null (x"00") bytes"). Tests `varbinary_host_variables_of_open_esql_tvg1742952540748` without a database and `varbinary_through_odbc_tvg1742952540748`.
  - The bytes of `BINARY`, `VARBINARY` and `LONG-VARBINARY` are sent as they are, also where the source is in Shift_JIS. With NULL in the indicator the length is not read. Test `binary_host_variables_by_their_bytes_tkm1742952540666_tvg1742952540748`.
  - A group of two items at level 49, the third form of tvg1742952540748, takes a binary column as `VARBINARY` does. It is sent as `VARCHAR` to a column of characters and as `SQL_VARBINARY` to a binary one. The page names dynamic SQL and `ALLOWNULLCHAR` for data into binary columns, so that is done from `USING` of `EXECUTE` and `OPEN` and with `ALLOWNULLCHAR`; in another static statement a binary column, and bytes which are no text, are the point `USQ110`.
- `SQLDescribeParam` tells the type. With PostgreSQL it is asked only for bytes which are not ASCII or have a backslash, as the others are the same either way.
- A static statement without `ALLOWNULLCHAR` sends the text as `VARCHAR` where the type is not known, as with `kind = "mysql"`, for which no driver is checked (xmk1742952487196).
- In dynamic SQL and with `ALLOWNULLCHAR`, bytes which are not ASCII or have a backslash are then the point `USQ113`: refused by default, `VARCHAR` at `unguaranteed`. Other text goes as `VARCHAR`; what a binary column of a server other than PostgreSQL makes of it is not checked. Test `level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`.
- In a source of another encoding than UTF-8, such as Shift_JIS, bytes which are not ASCII go to a binary column as they are. To a column of characters they are refused, as the code page of the client is not known. Test `level_49_group_through_odbc_tvg1742952540748`.
- An error which PostgreSQL has for the statement when it is asked, such as 42P01 of a table which is not there, is the error of the statement: the program gets SQLCODE -10000 with that SQLSTATE, and `WHENEVER SQLERROR` acts. 42P18, for which PostgreSQL tells no type (`:VX IS NULL`), tells only that the type is not known. With another server only a lost connection (class 08), a missing table (42S02) and a missing column (42S22) are errors of the statement; of these there is a unit test only, `errors_of_a_statement_which_is_described_hqm1742952528237`. Test `errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237`.
- Tests `level_49_text_into_binary_columns_through_odbc_tvg1742952540748`, `level_49_group_gets_a_binary_column_tvg1742952540748`, `level_49_group_through_odbc_tvg1742952540748`.
  - The declarations of `VARBINARY` and `LONG-VARBINARY` make the items of OpenESQL with OpenESQL and, for the dialect MF, without a precompiler; elsewhere they make those of Db2 (SC27-8845-02, Table 61). `SQL TYPE IS ROWID` is refused, as it is "Valid for DB2 ECM but only for DB2 for z/OS servers" (rno1742952542912, eqd1742952542107). Tests `sql_types_by_precompiler_guid_03f56450_guid_b5be97b5_rno1742952542912`, `rowid_of_db2_ecm_rno1742952542912_eqd1742952542107`.
  - A `PIC X` host variable goes as `PICXBINDING` says (ski1742952487030 of Visual COBOL 12.0, GUID-B62C5427 of 11.0). `DEFAULT` drops the spaces at the end and sends one space for one of only spaces, as fixed-length data (`SQL_CHAR`). `PAD` and `FIXED` keep the spaces, as fixed-length data. `TRIM` and `VARIABLE` are `DEFAULT` as variable-length data (`SQL_VARCHAR`). `TRIMALL` sends an empty string for one of only spaces. Test `picxbinding_through_odbc_ski1742952487030`. A date, a time or a timestamp which `DETECTDATE` translates is padded with spaces to the length of the host variable with `PAD` and `FIXED`, and has no spaces at the end with the others. Test `detectdate_server_through_odbc_xcz1742952523748`.
  - With SQL Server, `DEFAULT` sends fixed-length data in an SBCS locale and variable-length data in a DBCS locale. The description does not tell the locale, so a `PIC X` host variable with `DEFAULT` and `kind = "sqlserver"` is refused.
  - `CLOSE` of a cursor which is not open, or which `COMMIT` or `ROLLBACK` closed, is refused, as the pages give no SQLCODE for it; so is `FETCH` without `ANSI92ENTRY`.
  - A value longer than the buffer of `SQLGetData` comes in pieces, also when the driver gives `SQL_NO_TOTAL` for its length; another negative length is refused (test `lengths_of_sqlgetdata_with_sql_no_total`). Columns come back as text (`SQL_C_CHAR`), except binary columns and floating point columns for `COMP-1` and `COMP-2` (below): a number by its digits, a date, a time and a timestamp as such, which [Dates and times](#dates-and-times) puts into `PIC X`, a timestamp with the 1 to 9 digits of its fraction which the driver gives. They go into host variables as the same values of the answers do, with indicators and NULL (test `nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13`). A date, time or timestamp longer than its `PIC X` host variable is refused, as are a number too large for its host variable and NULL for one without an indicator in other than `FETCH` ([Errors of cursors, NULL and EXECUTE IMMEDIATE](#errors-of-cursors-null-and-execute-immediate)). A number for a host variable which is not numeric, such as `PIC X`, is refused, of a column and of a routine: the pages have only numeric host variables for numbers (uie1742952528511), and none tells how a number would be written as characters ([searched](../../evidence/sql.md#openesql-numbers-into-characters)); CAST in the SQL gives characters. `NaN` is refused yet, as is a date or time in a form which the answers do not have (test `cells_of_the_driver_hrdbrhesql13`); psqlODBC gives `infinity` as 9999-12-31 23:59:59. Test `not_done_through_odbc_yet_hrdbrhsqlo0b`.
- A number for a `PIC X` stops the program with `not supported: the number 5 which the database gives for QTY-TEXT, which is no numeric host variable, …` and the statement. Take it into a numeric host variable, or let the database write the characters, in its own form:

  ```

## SELECT INTO host tables

The example of SELECT INTO host tables with the answers of a description:

<!-- select-into-host-tables: cobol -->
```cobol
>>SOURCE FORMAT FREE
$SET SQL(GEN-SQLCA)
IDENTIFICATION DIVISION.
PROGRAM-ID. SELECTIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
77 SQLSTATE PIC X(5).
01 SQLCODE PIC S9(9) COMP-5.
01 NUMS.
   05 NUM PIC S9(4) COMP OCCURS 3.
PROCEDURE DIVISION.
    MOVE 0 TO NUM(1) NUM(2) NUM(3)
    EXEC SQL SELECT K INTO :NUM FROM T END-EXEC
    DISPLAY SQLCODE ' ' SQLSTATE ' ' '[' SQLWARN4 ']' ' ' SQLERRD(3)
            ' ' NUM(1) NUM(2) NUM(3)
    STOP RUN.
```
with four rows of `T`, it shows `+0000000001 21000 [W] +0000000003 +0001+0002+0003`:
<!-- select-into-host-tables: more -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2], [3], [4]]
```
With two rows it is refused at the default (`USQ086`); with `--unspecified USQ086=unguaranteed` it shows `+0000000000 00000 [ ] +0000000002 +0001+0002+0000`:
<!-- select-into-host-tables: fewer -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2]]
```
