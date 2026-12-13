# To do

## Find dynamic SQL by executing the program

`cobaltite sql` does this, with inputs which are [described in files](input.md#finding-dynamic-sql).
Still open:

- The picture in the desktop application does not show what was found. The data for it has
  the inputs of each arrow (`Transfer::inputs` in `crates/cobaltite-semantics/src/dataflow.rs`),
  but the application cannot execute programs, so there are none yet.
- It was only tried on programs written for the tests, on none from practice. These
  often need something which the interpreter refuses, such as `EXEC CICS`.
- Cursors and prepared statements are those of one program. Whether another one in the same
  source can use them has not been looked up for each precompiler.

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

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- What Micro Focus does differently from GnuCOBOL has not been looked up.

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
- Containers are only compared with the program to which a command passes the
  channel, not with those which that calls in turn.

## Small gaps of the command line and the desktop application

- The desktop application does not take over a file if it is already running, but
  starts once more.
- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](gui-features.md).

## Language server

- The extension for VS Code (`apps/cobaltite-vscode`) was run in VS Code 1.150 on
  Windows, by a script: problems, the outline, definitions, changes, and starting the
  server again. It can be packed and installed. It was not tried on other systems.
- Names for publishing the extension are to be chosen: its `publisher` is only
  there because it cannot be packed without one.
- Each change parses the whole file again. A generated program of 15,000 lines takes
  between one and two seconds (it was more than 10). What is left is spread all over the
  parser, so much better needs parsing only what changed. `parse_speed`, an
  example of `cobaltite-parser`, measures the parser and compares its results.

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
  test suite is not clear, and its reports say "NOT FOR DISTRIBUTION" and "COPYRIGHT
  1985". Two of its programs are in `crates/cobaltite-cobol/tests/data`. The same for the built-in copybooks.
- Keep the attribution to Koopa and its licence.

## The COBOL 85 test suite

`apps/cobaltite-cli/tests/nist.rs` executes the programs of the suite. How to call it
is at its top, and the results are in the tables next to it, in `tests/nist`. Of 396
programs 316 come to their end, 79 are refused, and 1 fails only because the program
which makes its file is refused (OBSQ4A).

Wrong results, without any message. cobc 3.2 does as the tests expect:

- `PROGRAM COLLATING SEQUENCE` is ignored (NC215A, NC219A).
- `SAME RECORD AREA` is ignored, the files do not share their record (IX205A, IX206A,
  ST131A).
- `PIC ABA`, with only `A` and `B`, is not edited: `DEF` is stored as it is, not as
  `D E` (NC114M).

Also wrong without a message, in what the parser does before parsing:

- `REPLACING` does not see a word which is continued on the next line as one word, and
  replaces its parts (SM206A, PST-TEST-006).
- `REPLACING` does not take the words of debugging lines into account when it looks for
  a text (SM206A, PST-TEST-009).
- A literal which is continued by a line with only a quote loses the spaces of that line
  (SM201A, COPY-TEST-11; also without `COPY`).

Not clear: `FUNCTION REM(3 / 2, .75)` gives 0.25 by the rules of IBM, as 3 / 2 has no
decimals there, and the test expects 0 (IF133A). In the same way `B / 2` as an argument
of `SUM` loses its decimals (IF138A). Look up whether that rule holds for
arguments of functions.

What programs are refused for most. The numbers are of programs with `IBM`, and many
have more than one reason:

| Reason | Programs |
| --- | --- |
| `ALTER` | 12 |
| `CLOSE` with `REEL`, `UNIT`, `LOCK` or `NO REWIND` | 12 |
| `USE FOR DEBUGGING` and `DEBUG-ITEM` | 10 |
| `CORRESPONDING` | 6 |
| `SELECT OPTIONAL` | 6 |
| Intrinsic functions, or arguments of them | 5 |
| Switches, such as `UPSI-0` | 4 |
| `LINAGE` | 4 |
| Reports | 4 |
| Records of different lengths | 4 |

With `COBALTITE_GOLDEN=full`, the test `golden` finds other syntax trees than those of
Java for IF117A and IF402M, and that K3IOA, K3IOB, K3SNA and K3SNB, which are copybooks,
are valid now. The sample which is checked by default does not have them. Review them, and
add them to `tools/golden-parser/*.corrected.tsv` if they are right.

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

Of `EXEC SQL`, these are refused: `SQLDA` and `DESCRIBE`, `FETCH` of several rows, and tables
as host variables. With `--sql hirdb` the `SQLCA` which its preprocessor adds is not there. The
answers in a [description](input.md#sql) cannot depend on what is in host variables.
`EXEC CICS` is not executed, so a `COMMAREA` can only be given to a program which has it
after `USING`.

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
