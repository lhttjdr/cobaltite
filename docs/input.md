# Describing the input of a program

`cobaltite run --input case.toml PROG.cbl` executes a program with what a file
describes: what `ACCEPT` gets, where files are, what the program is called with, the
date and time, what switches are at first, and what programs do which are not there.

**What the file does not tell is an error as soon as the program needs it.** Nothing is
made up. If something else should happen, the file has to say so, as below.

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs
switches = "101"                      # UPSI-0 and UPSI-2 are on
debugging = false                     # no USE FOR DEBUGGING

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

The key `format` is the version of the format, as in [rule files](semantic-rules.md). Any key
which is not known is an error. After the program, what was in the file but not needed is
reported, as it can be a mistake.

| Key | Without it | What can be there |
| --- | --- | --- |
| `accept` | an `ACCEPT` is an error | a list of texts, or `"standard-input"`, from which `STOP` with a literal then also takes a line |
| `keys` | an `ACCEPT` on the screen needs a terminal | a list of texts, one for each `ACCEPT` on the screen, see [below](#keys) |
| `arguments` | using the command line is an error | a list of texts, for `ACCEPT` from `ARGUMENT-VALUE`, `ARGUMENT-NUMBER` and `COMMAND-LINE` |
| `environment` | asking for an environment variable is an error, unless the program has set it | a table with the text of each, or `false` for one which is not there: `environment = { HOME = "/home/me", DEBUG = false }` |
| `now` | asking for the date or time is an error | a date and time with the difference to Greenwich, or `"computer"` |
| `tick` | the time stays the same | how many seconds pass each time that the program asks for the date or time, for programs which wait by that; only with a date and time as `now` |
| `switches` | testing a switch is an error, unless the program has set it | a text with 0 or 1 for each, from `UPSI-0` or `SWITCH-0` on; those after it are off |
| `debugging` | it is an error as soon as a section with `USE FOR DEBUGGING` could be performed | `true` or `false`: whether it is, as with `COB_SET_DEBUG` for GnuCOBOL and the run-time option `DEBUG` for IBM |
| `files` | opening a file which is not in it is an error | the paths |
| `other-files` | | `"environment"`: files which are not in `files` are found as without a description |
| `parm` | | the text of `PARM` in the job control. The program gets its length in two bytes, and then the text |
| `parameters` | using a parameter is an error; for `cobaltite sql` what is in it is not known | see below; not together with `parm` |
| `calls` | calling a program which is not there is an error, also with `ON EXCEPTION` | see below |
| `communication` | a program with a `CD` needs `--mcs` | see below |
| `sql` | executing SQL is an error | see below |
| `other-sql` | SQL without an answer in `sql` is an error | see below |
| `not-found` | 100, and with `--sql oracle` that of END_OF_FETCH: 1403, or 100 with MODE=ANSI | the `SQLCODE` if there is no row (left); see the options of Pro\*COBOL below (Pro\*COBOL Programmer's Guide 10.2, 14-14) |

Files which the program writes are written. `DISPLAY` is not changed by the description, except for the screen.

## Keys

`keys` has what is typed for each `ACCEPT` on the screen, which `--dialect MF`
[has](compatibility.md#the-screen-of-micro-focus), and `--dialect GC` [too](compatibility.md#the-screen-of-gnucobol):

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

Characters are typed as they are. `{{}` is a brace, and the others are `{Enter}`, `{Tab}`, `{BackTab}`, `{Left}`, `{Right}`,
`{Up}`, `{Down}`, `{Home}`, `{End}`, `{Backspace}`, `{Delete}`, `{Insert}`, `{ClearField}`, `{ClearToEnd}`, `{Undo}`, `{Esc}`,
`{PgUp}`, `{PgDn}` and `{F1}` to `{F12}`. It is an error if the `ACCEPT` ends before all of them are typed, or does not end.

The screen has 25 lines of 80 columns then. It is written to the standard output as text, as it is at each
`ACCEPT` and at the end. Colours are not in there. With `keys = []` a program can be executed which only displays something.

## Values

Items are named as in COBOL: `A`, `"A OF B"`, `"A(1, 2)"`. TOML needs the quotes if there is
more than one word. A number needs a number, and all others need a text. A text gets spaces
after it as with `MOVE`. An edited item gets its characters as they are.

A value has to fit: it is an error if characters or digits would be lost. `{ hex = "000C" }`
gives the bytes as they are for any item, and needs exactly as many as that has.

## Parameters

Each has the name of a parameter, and either `value` for all of it, or `values` for the items
in it. If these are not all of it, `rest` tells what is in the rest: `"spaces"`,
`"low-values"`, `"initialized"` for zeros in numbers and spaces in all others, or `"unknown"`.
Without that it is an error. Parameters at the end can be left out; then the program is called
without them, except for `cobaltite sql` (see below).

What is `"unknown"` can only be moved on as characters, by a MOVE of characters to characters
which are not JUSTIFIED, or by STRING of characters into characters; what it is moved to is then
not known either. STRING keeps what is not known of its target where it puts nothing. With
`DELIMITED BY` an item which is not all known is only taken if the delimiter is found before its
first byte which is not known; otherwise where it is is not known, and the program ends. Any other
use of it ends the program with an error which names the parameter: a comparison, arithmetic,
DISPLAY, STRING of or into national characters or numbers, or with a delimiter or POINTER which is
not known, UNSTRING, INSPECT, functions such as TRIM, a call of a program which is not in the run,
or a statement for files. It can be put into
the text of a dynamic SQL statement, which is then known only in part (see below). Compiled
programs do not have it.

A `COMMAREA` is described in the same way, if the program has it after `USING`.
For a program with `EXEC CICS` it is in `cics.commarea` instead.

## CICS

The table `cics` has what `EXEC CICS` gives: files, queues, what comes from the terminal, and more. See [cics.md](cics.md).

## IMS

The table `ims` has what DL/I gives to `EXEC DLI`, `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`: the PCBs, the databases with their
segments and records, and the input messages. See [dli.md](dli.md). The PCBs are the parameters of the program, so such a
description has no `parameters` or `parm`.

## Calls

Programs which are among the given sources are executed. Each entry for another one is for one
call of it, in the order of the file. With `repeat = true` it is for all calls from then on.

`sets` has items of the program which calls, or `GLOBAL` ones of those around it. They have to
be in what it passes `BY REFERENCE`. What is not in `sets` keeps its value.
`return-code` goes into `RETURN-CODE`; it is 0 if it is not there, as for a program which does
not set it. If the `CALL` has `RETURNING` with an item, `returning` has the value for that, and there is no
`return-code`, as `RETURN-CODE` is not set then. With `missing = true` the program cannot be called, as for `ON EXCEPTION`.

## Messages

For programs with the [communication module](communication.md), the messages which are there before
the program starts:

```toml
[communication]
configuration = "mcs.toml"            # the queues, terminals and destinations
started-by-queue = ["ORDERS", "EAST"] # only for a CD with INITIAL; or started-by-terminal

[[communication.messages]]
queue = ["ORDERS", "EAST"]            # all names of the queue; or terminal = "T1" for a CD FOR I-O
source = "T1"                         # the terminal which it is from; not known without it
text = "ONE ORDER"
times = 3                             # three of them; one without it

[[communication.messages]]
queue = ["ORDERS", "EAST"]
segments = ["A MESSAGE ", "WITH TWO SEGMENTS"]
ends-group = true
```

This needs `now`, as a message has the date and time when it arrived. Messages for a queue, or from a terminal, which
is disabled arrive when the program enables it. What the program did not receive is reported after it. So is what it sent
to destinations without a file or queue.

## SQL

There is no database, and nothing here knows what a statement does: `EXEC SQL` gets what the
file has for its text. Without a description, programs with it are not executed.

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
| `EXECUTE BEGIN ... END;` of Pro*COBOL, a block of PL/SQL | the same as `CALL`: `statement = "EXECUTE BEGIN ..."` |
| `CALL ... INTO` of Pro*COBOL | the same as `CALL`, and `rows` with one row for the value which is returned, or with none |
| `INSERT`, `UPDATE` or `DELETE` with `RETURNING ... INTO` of Pro*COBOL | the same as `SELECT ... INTO`: `rows` with one row, or with none for "not found" |
| Any other | `sqlcode`; if it has no entry, what `other-sql` says |

With `rows`, `sqlcode` is 0 if it is not there. A row has a value for each host variable, for a
structure one for each item in it. Tables get one row in each occurrence. `{ null = true }` needs an indicator, and leaves the variable as
it was. These can be there as well:

- `sqlstate`: without it `00000` or `02000` for 0 and "not found". For any other `SQLCODE` it is
  an error if it is not there, and one of the programs uses `SQLSTATE`.
- `row-count`: for `SQLERRD(3)`, with the same rule, after `INSERT`, `UPDATE`, `DELETE` and `MERGE`.
- `message`: for `SQLERRM`, which is empty without it.

An entry can be for certain values in the host variables which the statement uses, and for
`OPEN` also those in the query of the cursor. The others with the same text are for other values:

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number or { null = true }
rows = [["SMITH"]]
```

A name in `with` is written as in the statement; one of a table is `"NAMES(2)"`, one in a
structure `"REC.ID"`. It is an error if the statement does not use it.

In `OPEN ... USING`, the names in `with` are those of the host variables of the query of the cursor. A table
of `USING` gives a value for each of its elements, `NAME(1)` to `NAME(n)`: `n` is the number of `FOR :n OPEN`,
and without it all the elements of the smallest table. The answer can be written with or without the `FOR :n`.

### Several rows, and not the next one

`FETCH` with `PRIOR`, `FIRST`, `LAST`, `CURRENT`, `BEFORE`, `AFTER`, `ABSOLUTE` and `RELATIVE` needs a
cursor with `SCROLL`. Where it is after a `FETCH` beyond the ends is as in the SQL Reference of Db2.
That tells two things about `NEXT` after the last row and `PRIOR` before the first one, so a
`FETCH` for which it matters needs its own entry then.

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

### Keywords of Pro*COBOL as names

A variable may have the name of one of the keywords of Pro*COBOL (G appendix B on B-1 to B-3; 256
words, the same in 10.1, 10.2 and 11.2). Appendix B says that such a name cannot be "used as
variables in your program(s)", but 2-5 says that "any valid COBOL identifier can be used as a host
variable identifier", and the manual's own programs and examples declare variables with these names
and use them in SQL: `CONTEXT` (`EXEC SQL CONTEXT ALLOCATE :CONTEXT`) in the Sample Program ORACON
(chapter 12 of 10.1, 10.2, 11.2 and 26), `PRECISION` and `SCALE` in Sample Program 10 (11-33),
`FILENAME` and `DIRECTORY` (13-6, 13-19), `DATA` (10-15), and `HOUR` and `MINUTE` (4-17). They are
therefore not refused. "An error may result if they are used as the name of a database object such
as a column" (B-1) is the database, which is not here.

### EXEC SQL VAR and ARRAYLEN of Pro*COBOL

`EXEC SQL VAR` gives a host variable an external datatype of Pro*COBOL (G 4-34 to 4-36, E-66),
which changes what it sends and what it receives. `CHARF` keeps trailing blanks, `VARCHAR2` strips
them, `STRING` and `CHARZ` end with LOW-VALUE, `RAW` sends the bytes as they are, `VARCHAR`,
`VARRAW`, `LONG VARCHAR` and `LONG VARRAW` have a length field before the data (which a group can
hold as its first item), and the scale of `DECIMAL` and `DISPLAY` rounds the value. ANSI dynamic SQL
takes its type code and length from the VAR when `TYPE` and `LENGTH` are not set. The types `DATE`,
`NUMBER`, `VARNUM` and `ROWID` keep the bytes of the description and of the host variable as they
are. `CONVBUFSZ` has no effect, as there is no conversion between character sets. A host variable
of `PIC N` or `PIC G` cannot have a VAR.

`EXEC SQL ARRAYLEN` names the host variable which holds the dimension of a host table (G 6-12,
6-13): a statement uses that many elements, or fewer if the table is shorter.

### DESCRIBE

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
of each. Its last `SQLVAR` is for the number of rows, and has the flag `X'0002'`.

### Descriptors of Pro*COBOL

With `--precompiler-option DYNAMIC=ANSI`, or `MODE=ANSI`, Pro*COBOL keeps the descriptors of ANSI dynamic SQL:
`ALLOCATE`, `DEALLOCATE`, `SET` and `GET DESCRIPTOR`, `DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`, and
`USING [SQL] DESCRIPTOR` of `EXECUTE` and `OPEN`, and `INTO [SQL] DESCRIPTOR` of `FETCH` (Pro\*COBOL Programmer's Guide 10.2, chapter 10). `INTO DESCRIPTOR` of `EXECUTE` and `OPEN` is refused: the manual does not say which descriptor the host variables of `RETURNING` belong to.
Without the option they are refused. The descriptors live as long as the program runs; `GLOBAL` ones are known to all
files, `LOCAL` ones (the default) only to the file which allocated them.

`DESCRIBE OUTPUT` needs an answer with `columns`, each with what the database tells about the column:

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` is the type code which the database gives: an Oracle type with `TYPE_CODE=ORACLE`, an ANSI code of
Table 10-1 or the negative of an Oracle code with `TYPE_CODE=ANSI`. `oracle-length` is `LENGTH`, in characters for
NCHAR and otherwise in bytes. The others are optional: `precision`, `scale`, `nullable` (1 if the column can have
NULL values), `octet-length`, `internal-length`, `character-set`, `national-character` (2 for NCHAR or NVARCHAR2, 1
for a character column, 0 otherwise). A column has either `type` and `length` of Db2 or these, not both.
`DESCRIBE INPUT` tells `COUNT` and the names of the bind variables, as the text of the statement has them.

The DATA of an item is converted by its TYPE as the codes of Table 11-2 (11-12) have it: TYPE_CODE=ORACLE takes
those codes, TYPE_CODE=ANSI those of Table 10-1 (10-3) and the negative of an Oracle code. For a host variable of
`PIC X(n)`, VARCHAR (9) and VARRAW (15) have a length field of two bytes before the data, LONG VARCHAR (94) and LONG
VARRAW (95) one of four, and RAW (23) and LONG RAW (24) are the bytes as they are (4-6 to 4-8), as `EXEC SQL VAR`
gives them. With value semantics TYPE has to be set before DATA. What is refused, as the manuals do not tell it:

- NUMBER (2), VARNUM (6) and DATE (12), whose internal formats of Oracle no COBOL datatype has (Table 4-3 on 4-4),
  and the ANSI types NUMERIC, SMALLINT, REAL, DOUBLE PRECISION, DATE and CHARACTER VARYING, as the manual does not
  say which COBOL datatypes they are for;
- LENGTH without a value with TYPE_CODE=ANSI (the default lengths are not in the manual); RETURNED_LENGTH for
  anything but VARCHAR2 (1) and LONG (8), as it is "undefined for fixed-length character types" (10-12, 10-19);
  RETURNED_LENGTH in `PIC S9(9) COMP`, which 10-4 does not allow and the example on 10-6 has;
- what the runtime errors are: ALLOCATE of a descriptor which is allocated, DEALLOCATE of one which is not (10-10,
  10-11), SET VALUE n with n above COUNT, OPEN or EXECUTE with a descriptor whose COUNT is not the number of the bind
  variables, OPEN without USING for a statement which has them (10-18), and an item number which is not above 0
  (10-11). Table 8-4 has "07008 invalid descriptor count" and "07009 invalid descriptor index", but not which
  statements give them. Looked for in the Programmer's Guide 8.1.5 to 26 (chapter 10, appendix E, Table 8-4), the
  Release Notes 12.1 to 23, Getting Started 8.1.6 to 10.2, the Pro\*COBOL Supplement and the Pro\*C/C++ Programmer's
  Guide 1.8, and the SQL Language Reference 19, 23 and 26;
- INTO DESCRIPTOR of EXECUTE and OPEN, which is for the returning clause of DML (10-17, 10-18): no manual says which
  descriptor the host variables of RETURNING belong to, nor has an example (the Programmer's Guide 8.0.5 to 26, the
  SQL Language Reference 19, 23 and 26, the Pro\*C/C++ Programmer's Guide 19).

`FETCH ... USING DESCRIPTOR` is taken as `INTO DESCRIPTOR`: the example on 10-7 writes USING, the syntax on 10-19
INTO.

The SQLDA of Oracle dynamic SQL Method 4 is a group item of the program, named without a colon or
quotes: `DESCRIBE [SELECT LIST FOR] statement INTO group`, `DESCRIBE BIND VARIABLES FOR statement INTO group`,
and `USING DESCRIPTOR group` of `OPEN`, `EXECUTE` and `FETCH` (Pro\*COBOL Programmer's Guide 10.2,
chapter 11; see `docs/todo.md` #22 for what is not there). `DESCRIBE BIND VARIABLES FOR` takes the names of the
placeholders from the text of the prepared statement, so it needs no answer. `DESCRIBE SELECT LIST FOR`
needs one with `columns`, as for `DESCRIBE OUTPUT`, and for the SQLDA `nullable` is required, and `precision`
and `scale` for a NUMBER column. `OPEN` and `EXECUTE ... USING DESCRIPTOR` take the values of the bind
variables from the buffers which the SQLDA addresses, and match an answer by their names in the text of the
statement; `FETCH ... USING DESCRIPTOR` puts the rows into those buffers, with the types and lengths of the
SQLDA.

### WHENEVER of Pro*COBOL

The scope of a `WHENEVER` is positional: it holds to the end of the source file, also for the SQL
statements of the program units after the one it is in, until another `WHENEVER` for the same
condition replaces it (G 8-15, E-69). Its action is put at the statement, so the paragraph its label
names is one of the program with the statement; with none of that name there, it is not defined.

### Programs of one source

Cursors and prepared statements can be used by all programs in the same source file, and a
cursor can only be declared once in it. The documents of all three precompilers tell that.
`OPEN` in another program than the one with the `DECLARE` is refused if the query has
host variables, as it is not told which ones are meant there, unless `OPEN` has `USING`. Its host
variables give the values of those of the query, one for one, as in `DECLARE CURSOR` of the SQL
Reference of Db2; in an entry they still have the names of the query.

### After COMMIT, and the SQLCA

After `COMMIT` a cursor without `WITH HOLD`, and after `ROLLBACK` any, can be closed or not,
depending on the database. So a `FETCH` needs its own entry then. Opening a cursor which
is open is an error for the same reason.

The copybook of the `SQLCA` has to be found, with `--preprocess`, and `--sql` for the built-in one.
With `--sql hirdb` it is there without a copybook, as the preprocessor of HiRDB adds it; it is the
same one in all programs. It is refused for dialects with addresses of 64 bits, where its numbers
depend on the operating system.

### The SQLCA and the answers of Pro*COBOL

With MODE=ORACLE and ANSI13 the status is in the SQLCA, which has to be in the scope of the SQL
statements (G 2-7, 2-20, in the Programmer's Guide of 8.0.5 to 26); a program with an `SQLCODE` of its
own and no SQLCA is refused. Only 8-9 hints otherwise ("if you have explicitly declared SQLCODE and
not included SQLCA"), and it is about SQLGLM. With NESTED=YES, the default, the SQLCA, ORACA and SQLDA
of `EXEC SQL INCLUDE` are GLOBAL, so a nested program without its own has them (2-17, 14-23); one
which the program declares itself is as it is written, and with NESTED=NO none is GLOBAL.
`EXEC SQL INCLUDE SQLCA.ANX` gives an SQLCA which is EXTERNAL (2-20); a file of that name is found
before `SQLCA.cpy`. The ORACA is not filled: it is only with ORACA=YES (8-17, 14-24), which is refused.

An answer can set the flags SQLWARN2 to SQLWARN4 of the SQLCA (8-8, 8-9), which then set SQLWARN0:

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # NULLs were left out of a group function
```

SQLWARN1 is set when a text is cut, and SQLWARN5 to 7 are not in use. `WHENEVER SQLWARNING` is for
SQLWARN0 too, also with `sqlcode = 0` (8-11). A text longer than its host variable is cut, with its
length in the indicator; for `PIC N` and `PIC G` both count in characters (4-30). A number too
large for its host variable is an error of Oracle, SQLSTATE 22003 with ORA-01438 or ORA-01455 (4-31,
Table 8-4 on 8-24), which the guide does not tell apart: the answer has to give it as `sqlcode` and
`sqlstate`, and a row with such a number is refused. What `PIC N` sends are its characters.

### Options of Pro*COBOL

The options of Pro*COBOL which change what a program does are given as on its command line:
`--precompiler-option MODE=ANSI`, which can be repeated, or `precompiler-options = ["MODE=ANSI"]` in
`[source]` or in an `[[override]]` of a `cobaltite.toml`. They are only for `sql = "oracle"`. Those
of the command line come after those of the project. MODE sets the options of its Table 14-1, unless
they are given at the same level or a later one (Pro\*COBOL Programmer's Guide 10.2, 14-3). Without
any, they are those of MODE=ORACLE.

| Option | What it changes |
|---|---|
| `MODE` | ORACLE, ANSI, ANSI14 or ANSI13 (also ISO, ISO14, ISO13) sets the others (Table 14-1). With ANSI and ANSI14 the status variables are `SQLCODE`, `SQLSTATE` or the SQLCA, by which of them are declared, and where, as Table 8-5 says (8-28); what it does not support is refused. With ANSI an open cursor is not opened again (5-11), and a text cut without an indicator is no error (5-5). |
| `CLOSE_ON_COMMIT` | YES: COMMIT and ROLLBACK close all cursors without WITH HOLD (5-11, 14-11). |
| `DECLARE_SECTION` | YES: only items in a Declare Section are host variables (2-15, 14-13). |
| `END_OF_FETCH` | 100 or 1403: the `SQLCODE` when there is no row (14-14). `not-found` of the description wins. |
| `DYNAMIC`, `TYPE_CODE` | ANSI: for the descriptors of ANSI dynamic SQL (10-9). |
| `UNSAFE_NULL` | YES: a NULL without an indicator leaves the host variable as it was, which is then not known (5-4, 14-30). Only with MODE=ORACLE. |
| `VARCHAR` | YES: a group of two items at level 49 is a VARCHAR; NO is the default, and it is then two host variables (4-21, 14-31). |
| `ASSUME_SQLCODE` | YES: with MODE=ANSI or ANSI14, `SQLCODE` is a status variable also outside the Declare Section, and has to be declared (Table 8-6 on 8-29). Not with DECLARE_SECTION=NO (8-28). |
| `DBMS` | V7 or V8: a text cut without an indicator is no error (7-4). For a host table without an indicator table it is refused, as the Guide of 8.0.5 says that this stops with ORA-01406 (10-6). |
| `PICX` | VARCHAR2: `EXEC SQL VAR ... IS CHAR` is VARCHAR2 (1), which strips trailing blanks, and the type code of a PIC X in ANSI dynamic SQL is 1 (4-23, 4-37, 14-25). The answers are matched without trailing blanks either way. |
| `SELECT_ERROR` | NO: a `SELECT ... INTO` which finds more rows than it can hold gives no error; with ORDER BY it takes the first ones, without it the rows are not known, so the answer has to give those which it gets (14-27). |
| `COMMON_PARSER` | YES: a host variable without its colon is refused (Programmer's Guide 11.2, 14-33). Its other restrictions there are of the precompiler with a database, which is not here. |
| `DEFINE` | A symbol of `EXEC ORACLE IFDEF` (2-18, 14-14), as `--define` is. |
| `NESTED` | NO: the SQLCA, ORACA and SQLDA of `EXEC SQL INCLUDE` are not GLOBAL (2-17, 14-23); see above. |

Options which only change the listing, the messages or how fast the program runs, such as
HOLD_CURSOR, do nothing; any other option is refused, as are values which the manual does not allow
together. `EXEC ORACLE OPTION` in the source can only have those which do nothing, as the manual
takes the ones above only from the command line or a configuration file. With MODE=ANSI14 the
manual says on 3-11 and 3-12 that COMMIT and ROLLBACK close all cursors, but its Table 14-1 that
CLOSE_ON_COMMIT is NO: such a cursor may be closed, and a FETCH of it needs an answer in the
description.

## Finding dynamic SQL

The desktop application does the same with **Execute to find SQL…** under **Data**, and
shows the tables in its picture. The line to a table found so tells, when the pointer is on it,
the inputs, the text of each statement it was found from, with `…` for a part which is not known,
and whether it was only found from such a part. The API has these as `inputs`, `texts` and
`partial` of a `DataTransfer`. On the command line,
`cobaltite sql --input a.toml --input b.toml PROG.cbl` executes the program once for each
description, and prints the statements which it has put together, and their tables:

```
PROGRAM PROG
  PROG.cbl:21:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM CUST2023
          with a.toml
      DELETE FROM CUST2024
          with b.toml
  PROG.cbl:28:5: PREPARE S1 FROM :TXT
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes CUST2023, with a.toml
      CLEAR writes CUST2024, with b.toml
```

The first tables always hold. The last ones are only what these inputs lead to: others can lead
to other SQL, so what is not known stays there as such. What the program displays is
not shown. Files which it writes are written, and are there for the next input.

If a description lacks something, the program ends there with an error. What was found up to
that is still printed, and the exit status is 3. Often that is the way to write a description: the
error tells what it needs next. With `--all` every SQL statement is printed as well, in the
order in which they were executed, with the values of its host variables.

A parameter which the description does not have is there for `cobaltite sql`, as if it had
`rest = "unknown"` for all of it. A dynamic statement whose text is partly from such bytes is
printed with `…` for each part which is not known, and its tables are found from the rest, as
`CLEAR writes CUST2023, from part of the text, with a.toml`. Nothing is guessed for the rest: what
the statement does is not known, so neither is what it puts into the SQLCA or into host variables,
and using that, as WHENEVER does, ends the program. A cursor for such a statement cannot be opened,
nor can it be described. A statement which is all from such bytes is SQL which is not known.

For Pro*COBOL (`--sql oracle`), a table or a procedure after which `@` names a database link, as
`SCOTT.EMP@REMOTE.EXAMPLE.COM`, is shown as `SCOTT.EMP through the database link
REMOTE.EXAMPLE.COM`. For other databases `@` is part of the name.

For Pro*COBOL, `AT` and the database go before the statement which an answer is for: `AT REMOTE
DELETE FROM T1` needs `statement = "AT REMOTE DELETE ..."`, as an answer for `DELETE ...` is for
the default database. With `AT :DB-NAME` it is `"AT :DB-NAME DELETE ..."`, and `with = { DB-NAME =
"ORACLE1" }` tells the databases apart. `OPEN` of a cursor has the `AT` of its `DECLARE`, and
`PREPARE`, `EXECUTE` and `DESCRIBE` that of the `DECLARE STATEMENT` of their statement. `COMMIT` and
`ROLLBACK` close only the cursors at their own database. A table is shown as `EMP at the database
REMOTE`.

## Directives of Micro Focus

The project files of the IDE of Micro Focus (`.cblproj`, `.mfproj`) are not read, and the
settings of its project properties are not either, such as the `DIALECT` there. What such a
setting says is written as a directive of Micro Focus, each a text as after `$SET`, in
`cobaltite.toml` or on the command line. They are only for the dialect `mf`.

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives 'DIALECT"OSVS" USE"proj"' PROG.cbl
```

`DIRECTIVES"file"`, `DIR"file"` and `USE"file"` read a file of directives where they are. A
file is looked for in the folder of the project (on the command line: the current folder)
and then in the folder of the environment variable `COBDIR`; a name without an extension is
tried with `.dir` first.

The directives count in the order of the manual of Micro Focus (GUID-BC811861 of Visual
COBOL 8.0), and what comes later overrides what comes before it:

1. `cobol.dir`, in the current folder and then in `etc` below `COBDIR`, unless `NOCOBOLDIR`
   is given.
2. The options `-C` in `$COBDIR/etc/cobopt`, then those in the environment variable `COBOPT`.
   The manual has these for UNIX only, so they are read on UNIX only.
3. The directives of `cobaltite.toml` and those of the command line.
4. `$SET` in the source.
