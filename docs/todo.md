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
- The other `-std` than `ibm` and `mf`, and 32-bit, have no rules. For these two:
  `--rules GC,GC+IBM` and `GC,GC+MF`.
- `-std=mf` fills data without a `VALUE` with spaces. `data-without-value` has no such value yet, so
  programs are not executed with `GC,GC+MF`.
- "GnuCOBOL (64-bit)" is in the compiler list of the desktop application, but nobody
  has selected it there and looked at the layouts yet.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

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
- Each change parses the whole file again. A generated program of 15,000 lines takes
  between one and two seconds (it was more than 10). What is left is spread all over the
  parser, so much better needs parsing only what changed. `parse_speed`, an
  example of `cobaltite-parser`, measures the parser and compares its results.

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- Nested programs, `CANCEL` of the program named in an item, and parameters which
  share storage.
- `INITIALIZE` and reference modification of a group with an
  `OCCURS DEPENDING ON`.
- `RECORD VARYING ... DEPENDING ON`, and `SORT` with records of different lengths.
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

1. `DISPLAY` of a function which gives a number, `MAX` and `MIN` for characters, the
   other intrinsic functions, and those of `COMP-1` and `COMP-2` items.
2. `SEARCH`, and `EXTERNAL` files.
3. `COMP-1` and `COMP-2` for IBM: hexadecimal floating point, with the rules for
   precision of its Programming Guide. `Float` in `crates/cobaltite-runtime` is there
   for expressions already.
4. For IBM `NUMVAL` is in fixed point, but the Programming Guide does not have it
   among the functions which are. Find out with a real compiler.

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
