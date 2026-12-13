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

- The other `-std` than `ibm` and `mf`, and 32-bit, have no rules. For these two:
  `--rules GC,GC+IBM` and `GC,GC+MF`.
- Without a `VALUE`, items with `SIGN SEPARATE` start as zero with `-std=ibm` as well. With
  `GC,GC+IBM` they are `LOW-VALUES`, like all others.
- The bytes which `SYNCHRONIZED` leaves free are filled by cobc like what is next to them, such as with
  spaces. `cobaltite run` has zeros there.
- "GnuCOBOL (64-bit)" is in the compiler list of the desktop application, but nobody
  has selected it there and looked at the layouts yet.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- What Micro Focus does differently from GnuCOBOL has not been looked up.
- Nobody has looked at this in the desktop application yet; only its types and
  what it gets were checked.

## Data of GnuCOBOL's test suite

`cobaltite check --dialect GC` reports some things in about 35 of the 1255 programs of the
test suite of GnuCOBOL 3.2 which cobc compiles. How to repeat it is in
[corpus.md](corpus.md). What is left is mostly about options of cobc which we do not have:

- `PI` and `E` are functions without `FUNCTION`, by the option `-fintrinsics`.
- `TEST-VAR` is in a copybook which is only found with the option `-ext=inc`.
- `ID` is a name with `-fnot-reserved=ID`, `COMP-1` a verb with `-freserved`, and `%47` an
  octal literal with `-fhp-octal-literals`.
- `BINARY-C-LONG`, `SIGNED-LONG` and `UNSIGNED-LONG` have no length, as it depends on the
  system cobc was made for. It can be given in a rule file.
- `NOTDEFINED` is below a condition on constants which is never true, where cobc does
  not look at names.
- A dozen programs have a `CONTROL DIVISION` of GCOS. Others which are not parsed have
  the `COBOLX` format, the graphical controls of ACUCOBOL, and superfluous or missing
  periods.

## Calls

- How Micro Focus, Fujitsu and Hitachi pass a numeric literal to `CALL` is not
  in our rules (`numeric-literals` in `crates/cobaltite-rules/rules`), so it is not
  compared with the parameter. The documentation of Visual COBOL has to be read
  with a browser.
- `DATALENGTH` of `EXEC CICS LINK`, `RETURN` and `START` with data for the next
  transaction, and containers are not compared with the program which gets them.

## Small gaps of the command line and the desktop application

- Nobody has started the desktop application with a file to open yet: it was only
  compiled. It also does not take over a file if it is already running, but
  starts once more.
- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](gui-features.md).

## Language server

- The extension for VS Code (`apps/cobaltite-vscode`) was run in VS Code 1.150 on
  Windows, by a script: problems, the outline, definitions, changes, and starting the
  server again. It can be packed and installed. It was not tried on other systems.
- Names for publishing the extension are to be chosen: its `publisher` is only
  there because it cannot be packed without one.
- After a change only the sentences and the descriptions of data which the change can
  reach are parsed again (`cobaltite_core::kept`). Still done for the whole file: reading
  it into tokens, making the tree from what was kept, the index, and the semantic model.
  For a generated program of 15,000 lines that is about a second altogether.
  `parse_speed`, an example of `cobaltite-parser`, measures the parser and compares its
  results; `change_speed`, an example of `cobaltite-backend`, measures all of it.
- Always parsed again are the sentences with tokens which `REPLACING` puts in more than
  once, and those with text from both the file and a copybook after the change. How much
  memory is needed for what is kept of an open file was not measured.

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- By the rules of GnuCOBOL (`--dialect GC`): quotients in the middle of an expression,
  `SORT`, `INDEXED` and `RELATIVE` files, records of different lengths, `ACCEPT` from the
  console, files whose name is in an item, `WRITE` without `ADVANCING` for a printer, and
  `DISPLAY` of `COMP-5` with decimals.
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
2. `COMP-1` and `COMP-2` for IBM: hexadecimal floating point, with the rules for
   precision of its Programming Guide. `Float` in `crates/cobaltite-runtime` is there
   for expressions already.
3. For IBM `NUMVAL` is in fixed point, but the Programming Guide does not have it
   among the functions which are. Find out with a real compiler.

Rules which differ between compilers go into `crates/cobaltite-rules/src/run.rs`. What
GnuCOBOL does is found out by running cobc, never by reading the source of
libcob, which is under the LGPL. `crates/cobaltite-interp/examples/fuzz_cobc.rs`
compares random programs; it does not make any with files yet.

## Compile programs

The intermediate representation (`crates/cobaltite-ir`) was made so that a compiler
can be put behind it, such as LLVM: the types, the precision of each result and
the flow of control are explicit in it. `cobaltite-runtime` does not know the syntax
tree, so compiled programs can use it. They have to do the same as
`cobaltite-interp`. Nothing of this has been started.
