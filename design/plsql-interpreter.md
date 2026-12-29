# The interpreter of PL/SQL

## Purpose and limits

With `plsql = "interpreter"` in `[database]`, Cobaltite executes the blocks of PL/SQL of a Pro*COBOL program itself. All SQL, in a block or not, goes to the database of `connect`, or to the answers of the description. The interpreter has no SQL engine.

- The PL/SQL Language Reference of the release (`LR 19`, `LR 23` in the table), the SQL Language Reference and the PL/SQL Packages and Types Reference are the specification. Where they are silent, a value measured on Oracle Database Free 23.26 is taken, or the block is refused.
- `kind` names the release: 19, 21, 23 or 26. It chooses texts of errors and features (`Options::version`).
- `run` and compiled programs share the code. The Java runtime does not have it and refuses the setting.
- Without the setting a block goes to the database, or without `connect` to the answers. What binds and cursors do there is in [procobol-runtime.md](procobol-runtime.md).
- Users read [the guide](../docs/using/input/interpreters.md); what was measured is in [the evidence](../docs/evidence/plsql.md).
- Cases: [cases/plsql-interpreter.tsv](cases/plsql-interpreter.tsv). It has one row for a rule; the single values are in `crates/cobaltite-plsql/tests/cases/*.toml`.

## Parts

In `crates/cobaltite-plsql/src`:

| File | What it has |
| --- | --- |
| `lexer.rs`, `parser.rs`, `ast.rs` | The text of a block to its tree. `Unparsed::Syntax` is an error of the program (ORA-06550), `Unparsed::NotYet` a refusal |
| `run.rs` | `run`, `run_block`, `create`, `drop_object`; `Checker`, which compiles; `Machine`, which executes; `fitted`, `assignable`, `resolve_overload`, `order`, `arithmetic` |
| `value.rs` | `Value`, `Type`, `Family`, `Lob` |
| `number.rs`, `math.rs`, `binary.rs` | NUMBER (base 100, 40 digits), its functions, IEEE 754 numbers |
| `datetime.rs`, `zones.rs` | Dates in the Julian and Gregorian calendar, intervals; time zones as offsets |
| `convert.rs` | Texts of numbers and dates, format models, `Nls` |
| `collections.rs`, `composite.rs` | Associative arrays, nested tables, varrays, records |
| `functions.rs`, `case_map.rs` | Functions of SQL in expressions; the measured upper and lower case of characters |
| `dbms_lob.rs`, `utl_raw.rs`, `packages.rs` | DBMS_LOB, UTL_RAW, DBMS_OUTPUT, DBMS_RANDOM |
| `session.rs`, `stored.rs` | USER, UID, SYS_CONTEXT, SYS_GUID; stored subprograms and packages |
| `charset.rs` | The database character set of the block that runs (thread-local) |
| `cases.rs` | The format of the case files |

`crates/cobaltite-description/src/sql/interpreted.rs` puts it beside a database: `Interpreted` is a `Database` which holds the real one (`inner`) and the sessions. `Inner` gives the SQL of a block to that database, `Answers` to the description. Both are the trait `Sql`.

## Data and states

**A value** is a `Value`. A NULL has no type of its own. An empty text is NULL, except where it goes into a CHAR, which is filled with blanks.

- `Integer` says whether it wraps (SIMPLE_INTEGER) or overflows (PLS_INTEGER).
- `Text` and `Char` differ in comparison: two CHARs or literals are padded with blanks, anything else is not. `NText` and `NChar` are the same in the national set.
- A `Lob` holds its whole value with `open`, `temp` and `valid`. Assignment copies it. FREETEMPORARY makes it invalid, not NULL.
- A `Cursor` is the number of a cursor in the machine, so two variables can be one cursor.

**A session** (`Session`) belongs to a connection: the buffer of DBMS_OUTPUT, the seed of DBMS_RANDOM, stored subprograms, packages and their variables. CONNECT makes a new one. Without `connect` there is one for the run.

**A machine** lives for one block: frames of variables, binds, open cursors with their state, the exceptions being handled, `SQL%ROWCOUNT` and the counts and exceptions of the last FORALL.

**How a statement ends** is a `Stop`:

| `Stop` | Meaning | Who takes it |
| --- | --- | --- |
| `Raised` | An exception, with code, message, lines and the exception below it | The first handler that has it, in this block or one around it |
| `Refused` | Something not supported | Nobody: it ends the block |
| `Compiled` | An error of the compilation found before the others, such as PLS-00215 of a type | The compilation: it is ORA-06550 |
| `Exit`, `Goto`, `Return` | Control | The loop, the block with the label, the subprogram |

## Steps

### A block

1. `Interpreted` decodes the text and the binds from the character set of NLS_LANG, sets the database character set and the sizes of text binds, and refuses CHARF and text binds whose size is not known.
2. `run_block` refuses a character which the database character set does not have, in the text or in a value.
3. `executed` reads the time zones of the session and of the database if the text has a word of time zones, else marks them as not read.
4. It parses. A syntax error is ORA-06550.
5. The binds are numbered by their first places and get their types. A host table is an associative array.
6. `Checker` compiles the whole block and collects its errors. With a database, the database parses each statement of SQL here, and a name that is no column becomes a bind. A refusal goes first; else the first 20 errors are one ORA-06550. Until here nothing has run.
7. Host tables whose elements the block only gives values are emptied.
8. `Machine` executes. Cursors that are still open are closed at the end, also after an error.
9. After a normal end host tables are given back, then the other binds. After an error none is.
10. `Interpreted` encodes the values and cuts a text longer than the bind of the client, which `USQ056` then decides.

### An exception

- `Raised` goes to the handlers of the block it is in. An exception of a declaration goes to the enclosing block.
- While a handler runs, its exception is on the stack `handling`: SQLCODE, SQLERRM and `RAISE;` read the top.
- An exception raised in a handler goes out on top of the handled one, and both are in the message.
- Each subprogram it leaves adds its ORA-06512 line, with the line where the statement begins.
- What the block changed in the database before an unhandled exception stays in the transaction. Oracle undoes it: rows of state `defect`.

### A call of a subprogram

1. `resolve_overload` chooses by names, number and types of the arguments: none is PLS-00306, two are PLS-00307.
2. An IN parameter whose argument is a variable of the same type is that variable, not a copy. A stored subprogram gets a copy.
3. OUT and IN OUT are copies, given back only after a normal end. OUT begins as NULL.
4. A stored subprogram sees no variable of its caller.

### CREATE, DROP and CALL

CREATE compiles the subprogram and keeps it in the session; nothing goes to the database. CALL is made into a block. A name which is not there is ORA-06576. A stored subprogram that only the database has is not found by a block or CALL, which end with an error as if it were nowhere: a row of state `defect`.

### An assignment

`fitted` is the only place where a value goes into a variable. It converts, checks size, precision and NOT NULL, and pads. `assignable` and `fit` decide at compile time whether the types go together (PLS-00382). Both must be changed together, or a block compiles and then fails with the wrong error.

## Decisions

| Decision | Reason |
| --- | --- |
| The whole block is compiled before anything runs | Oracle does so, and a refusal must not leave half a block done |
| The interpreter keeps characters and counts bytes in the database character set | Sizes of CHAR and VARCHAR2 are in bytes of that set (LR 23, 3-1); a character without a code there is refused, as its bytes are not known |
| The connection beside the interpreter is in UTF-8 | Values of SQL then come without loss whatever NLS_LANG says |
| Time zones are read once, before the block | The conversions have no access to the database |
| Time zone regions are refused, offsets are not | The offsets of a region are in the time zone file of the database |
| SYSDATE asks the database | It is the clock of its system (SQL Language Reference 19, ch. 7) |
| A CAST whose rounding depends on the optimizer is refused | Oracle gives 12.5 at the first use and 13 at the next (measured) |
| Case files instead of tests in Rust | Oracle runs the same files, and so could a second implementation |
| No Java version | The interpreter is optional beside the database (`docs/translation/java.md`); no other reason is recorded |

## Refusals

- Everything `NotYet` ends with "not supported yet in PL/SQL: …" and is found before the block runs where the types show it.
- A refusal which depends on a value comes while the block runs. What the block sent to the database before it stays.
- Points: `UPL001` (length of a CHAR parameter OUT), `UPL002` (variables of INTO after an exception), `UPL005` (a host variable, or a bind variable of a block of EXECUTE IMMEDIATE, in USING IN OUT), `USQ051` (CHARF binds), `USQ056` (texts cut to the bind), `USQ096` (a VARCHAR longer than its length field).
- Settings are refused when the description is read: no version in `kind`, a version not listed, `[database.session]` where nobody reads it.

## Known limits

- Formats of dates and numbers are those of the territory AMERICA, whatever NLS_LANG or ALTER SESSION says: a row of state `defect`.
- CREATE and DROP of a stored subprogram do not commit: a row of state `defect`.
- The variables of INTO after a SELECT or FETCH that raised an exception, but not after a SELECT INTO without a row (`after_into`, by `no_row` and not by SQL%ROWCOUNT or the code, which a subscript in FETCH could give too; Example 12-3, LR 23, 12-8), and after a DML statement of no row, are `Value::Undefined`, with what Oracle Database Free leaves there inside (LR 23, 7-2). After TOO_MANY_ROWS a bind variable gets back what it had (`bind_targets`, `put_back`), as measured. `Machine::look` stands before each read of a variable: it ends the block (`UPL002`), or takes what was left. An assignment replaces the mark; an OUT parameter hands it on (`passed_on`); a host variable that has it at the end goes to the caller (`Session::undefined_binds`). A new read of `Variable::value` needs `look` before it.
- An actual parameter OUT or IN OUT after a subprogram that ended with an exception keeps its value. The manual calls it undefined (LR 23, ch. 9), and the user is not told: a row of state `defect`.
- An unhandled exception does not undo the changes of the block, nor those of a FORALL before its missing element: rows of state `defect`.
- A dynamic block without time zones takes them away from the block around it: a row of state `defect`.
- Not yet: `q'...'`, NOCOPY, AUTHID, locators and cursor variables of the program as binds, an exception raised in a handler inside another handler.

## To change something

- A rule of a value: first a case in `tests/cases/*.toml` with its page, then `fitted` or the module of the type, then the compile-time side.
- A new function of SQL: its types in the checker and its value in `functions.rs`; a CLOB argument is a case of its own (`lob_functions.toml`).
- Cases with `database = true` run only at a database: `cases_of_plsql_by_oracle` and `cases_of_plsql_in_ja16sjis_by_oracle` of `cobaltite-description`, which are ignored without one. They also run all other cases in Oracle itself.
