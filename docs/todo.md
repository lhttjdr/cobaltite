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
4. Of the keywords of the grammar which IBM does not reserve, these cannot be names
   in some statements: `B-NOT`, `CHAIN`, `COMMIT`, `END-ACCEPT`, `END-CHAIN`,
   `END-WAIT`, `EQUALS`, `ERASE`, `EXAMINE`, `EXCEEDS`, `EXHIBIT`, `IDENTIFIED`,
   `INITIALISE`, `RAISE`, `ROLLBACK`, `THREAD-LOCAL-STORAGE`, `TRANSFORM`, `UNEQUAL`,
   `UNLOCK`, `VALIDATE`, `WAIT` and `XOR`. Most start a statement or are an operator,
   so the parser would have to know which dialect it reads. Also `FLOAT` and `DOUBLE`
   as names of groups, and `INITIALIZE DEFAULT OF G`.
5. Not checked for the standards: `OCCURS` at level 01, and debugging lines, which
   2014 may have removed.
6. ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL have no versions yet.

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](gnucobol-layout.md).
Still open:

- `OCCURS DEPENDING ON` is not compared with the compiler.
- `-std=ibm`, `-std=mf` and others store binary items in other sizes. There is
  no option for them, nor for 32-bit.
- "GnuCOBOL (64-bit)" is in the compiler list of the desktop application, but nobody
  has selected it there and looked at the layouts yet.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- `cobaltite run` refuses programs with `OCCURS DEPENDING ON` in a type, because the
  reference does not tell which copy is meant (`cut` in
  `crates/cobaltite-ir/src/lower.rs`).
- What Micro Focus does differently from GnuCOBOL has not been looked up.
- Nobody has looked at this in the desktop application yet; only its types and
  what it gets were checked.

## Data of GnuCOBOL's test suite

`cobaltite check --dialect GC` reports 87 things in 55 of the 1255 programs of the test
suite of GnuCOBOL 3.2 which cobc compiles. How to repeat it is in
[corpus.md](corpus.md). 7 of them are about names, and stay for now:

- `PI` and `E` are functions without `FUNCTION`, by the option `-fintrinsics`.
- `TEST-VAR` is in a copybook which is only found with the option `-ext=inc`.
- `NOTDEFINED` is below a condition on constants which is never true, where cobc does
  not look at names.

The others are not about names:

- Lengths which are not known: `ANY LENGTH`, `BINARY-C-LONG`, `SIGNED-LONG`, `COMP-9`,
  `COMP-10`, `COMP-15`, `EXTERNAL-FORM`, `PICTURE L`, `OCCURS UNBOUNDED`, items which
  get their picture from `VALUE`, and after octal literals of HP.
- 19 programs are not parsed, among them: `CONTROL DIVISION` of GCOS, the `COBOLX` format, literals
  of ACUCOBOL such as `B#101`, its graphical controls, `B-OR` in parentheses, words
  changed by `-freserved`, superfluous and missing periods.

## Calls

- `EXEC CICS LINK` and `XCTL` with a `COMMAREA` are not compared with the
  `LINKAGE SECTION` of the program which is called.
- Numeric literals as arguments of `CALL` are not checked.

## Small gaps of the command line and the desktop application

- Built-in copybooks only work in the desktop application, not in the command line.
- The desktop application cannot be started with a file to open. This was the only
  feature of the Java version which seemed worth adding; its debug window and log
  levels did not.
- [gui-features.md](gui-features.md) is out of date.

## Language server

- It was only tried with a client in its tests, not in an editor.
- There is no extension for VS Code.
- `CALL` does not lead to the program, nor are calls between programs checked:
  that needs the index of the project, which the desktop application has.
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
