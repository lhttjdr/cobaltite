# To do

## Find dynamic SQL by executing the program

The picture of the data flow finds the tables of dynamic SQL from the program
text alone (`crates/cobaltite-semantics/src/texts.rs`): from literals, MOVE, STRING
and groups. What comes from elsewhere stays a `?`, so a table of which the name
is read from a file or a table is not known.

With given input the program could be executed up to each PREPARE and EXECUTE
IMMEDIATE, where the whole text is in the variable.

The interpreter (`cobaltite-interp`) already supports STRING, reading files, and
CALL between the programs of a project. What is still needed, in this order:

1. A description of the input: what ACCEPT gets, files, the parameters of the
   program (PARM, COMMAREA), date and time, and what programs which are not
   there return.
2. EXEC SQL: record the statement, and return rows and SQLCODE from the
   description. Often the name of a table is itself read from a table, so
   without these rows the program does not get any further.
3. In the picture, mark what was found this way, with the input which led to
   it. It only holds for that input: another one can take another branch. The
   results of several inputs can be put together, but are still not all there
   can be.

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialect-versions.md).
Open:

1. Micro Focus: the words which came with levels 13, 14 and 17 to 21. They are in
   the documentation of Visual COBOL, which has to be read with a browser.
2. NetCOBOL: reserved words after V10.2, and what V13 added. Needs a later
   COBOL文法書.
3. ISO 2023: reserved words, and checking the marks; needs the standard.
4. Words such as `FORMAT`, `COLUMNS` and `SCREEN` are not parsed as names of data
   items, although IBM does not reserve them. The same for `DEFAULT`, which it only
   reserves since 6.1.
5. Not checked for the standards: `OCCURS` at level 01, and debugging lines, which
   2014 may have removed.
6. A warning about a reserved word with digits shows only its first token, such as
   `POINTER-` for `POINTER-32`.
7. 21 of the 510 files of the NIST suite are not parsed completely. Look into why.
8. Run the NIST suite again with `--strict --dialect MF:12`: nothing should be left.
9. ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL have no versions yet.

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](gnucobol-layout.md).
Still open:

- `OCCURS DEPENDING ON` is not compared with the compiler.
- The other `-std` than `ibm` and `mf`, and 32-bit, have no rules. For these two:
  `--rules GC,GC+IBM` and `GC,GC+MF`.
- "GnuCOBOL (64-bit)" is in the compiler list of the desktop application, but nobody
  has selected it there and looked at the layouts yet.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- `SAME AS A OF B`: the grammar only takes one name, and skips the rest.
- Not reported, although cobc refuses it: `PICTURE` or `USAGE` next to `TYPE`, a
  `VALUE` both in the type and the item, and entries below an item with `TYPE`.
- `cobaltite run` refuses programs with `OCCURS DEPENDING ON` in a type, because the
  reference does not tell which copy is meant (`cut` in
  `crates/cobaltite-ir/src/lower.rs`).
- What Micro Focus does differently from GnuCOBOL has not been looked up.
- Nobody has looked at this in the desktop application yet; only its types and
  what it gets were checked.

## Names which GnuCOBOL knows

`cobaltite check --dialect GC` still reports these as not defined, in programs of the
test suite of GnuCOBOL 3.2 which cobc compiles:

- the special register `COB-CRT-STATUS` (56 times);
- words taken for names where the grammar does not know the syntax: `MODE` and the
  kinds of `ROUNDED` (`AWAY-FROM-ZERO`, `NEAREST-EVEN`, `TRUNCATION`, ...), `STATIC`
  in `CALL`, `OMITTED`;
- names defined by `VARYING` in a data description, which is for `VALIDATE`;
- keys made of several items (`SPLIT-KEY2`), and names of reports.

To repeat it, take the programs out of the `AT_DATA` parts of
`tests/testsuite.src/*.at` for which `AT_CHECK` expects the compiler to return 0.
It is not known for each of the names left over why it is reported.

## Calls

- How Micro Focus, Fujitsu and Hitachi pass a numeric literal to `CALL` is not
  in our rules (`numeric-literals` in `crates/cobaltite-rules/rules`), so it is not
  compared with the parameter. The documentation of Visual COBOL has to be read
  with a browser.
- `DATALENGTH` of `EXEC CICS LINK`, `RETURN` and `START` with data for the next
  transaction, and containers are not compared with the program which gets them.

## Small gaps of the command line and the desktop application

- Built-in copybooks end in `.cpy`, so `COPY` does not find them in a project whose
  `extensions` of copybooks do not have that.
- Nobody has started the desktop application with a file to open yet: it was only
  compiled. It also does not take over a file if it is already running, but
  starts once more.
- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](gui-features.md).

## Language server

- It was only tried with a client in its tests, not in an editor. The extension for
  VS Code (`apps/cobaltite-vscode`) was never run in it, nor packed.
- Names for publishing the extension are to be chosen: its `publisher` is only
  there because it cannot be packed without one.
- Right after a file was opened, `CALL` does not lead to programs in other files
  which were not read yet, and the editor is not told so.
- Each change parses the whole file again. A generated program of 15,000 lines took
  more than 10 seconds, nearly all of it in the parser.

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` and intrinsic functions.
- More than one record layout in use for a file, as for header and detail lines.
- Indexed and relative files, and `SORT`. The interpreter has them, or is
  getting them; `cobaltite-java` refuses them by their `SELECT` and `SD`.
- `REDEFINES` where both items are used, `RENAMES`, and `OCCURS DEPENDING ON`
  in a group which is used as a whole.
- `CALL` of the program named in an item, nested programs, `LOCAL-STORAGE`, and
  parameters which share storage.
- `IS NUMERIC` for numbers, `DISPLAY` of a number with `SIGN TRAILING SEPARATE`,
  groups with `SIGN LEADING` without `SEPARATE`.
- The rules of GnuCOBOL (`--dialect GC`): only those of IBM are followed.
- It was only tried on programs written for the tests, on none from practice.
- The desktop application does not have it, only the command line.

## Before publishing

- Find out whether the test data may be distributed: the licence of the COBOL 85
  test suite is not clear. The same for the built-in copybooks.
- Keep the attribution to Koopa and its licence.

## Execute more of COBOL

What `cobaltite run` does not support is in the table of
[compatibility.md](compatibility.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. Declaratives (`USE AFTER ERROR`): `done` in `crates/cobaltite-interp/src/files.rs`
   is where every error of a file ends up.
2. `SORT` for tables, and `SORT-RETURN`: GnuCOBOL sets it to 16 if a file of
   `USING` is not there, and goes on; we end the program.
3. `EXTERNAL` and `GLOBAL` data, `COMP-1` and `COMP-2`, the other intrinsic
   functions.

Rules which differ between compilers go into `crates/cobaltite-ir/src/rules.rs`. What
GnuCOBOL does is found out by running cobc, never by reading the source of
libcob, which is under the LGPL. `crates/cobaltite-interp/examples/fuzz_cobc.rs`
compares random programs; it does not make any with files yet.

## Compile programs

The intermediate representation (`crates/cobaltite-ir`) was made so that a compiler
can be put behind it, such as LLVM: the types, the precision of each result and
the flow of control are explicit in it. `cobaltite-runtime` does not know the syntax
tree, so compiled programs can use it. They have to do the same as
`cobaltite-interp`. Nothing of this has been started.
