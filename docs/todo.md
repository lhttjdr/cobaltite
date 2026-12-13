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
- `-std=ibm`, `-std=mf` and others store binary items in other sizes. There is
  no option for them, nor for 32-bit.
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
  test suite is not clear, and its reports say "NOT FOR DISTRIBUTION" and "COPYRIGHT
  1985". Two of its programs are in `crates/cobaltite-cobol/tests/data`. The same for the built-in copybooks.
- Keep the attribution to Koopa and its licence.

## The COBOL 85 test suite

`apps/cobaltite-cli/tests/nist.rs` executes the programs of the suite. How to call it
is at its top, and the results are in the tables next to it, in `tests/nist`. Of 397
programs 220 come to their end, 176 are refused, and 1 fails only because the program
which makes its file is refused.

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
decimals there, and the test expects 0 (IF133A). Look up whether that rule holds for
arguments of functions.

What programs are refused for most. The numbers are of programs with `IBM`, and many
have more than one reason:

| Reason | Programs |
| --- | --- |
| Declaratives | 82 |
| Intrinsic functions, or arguments of them | 19 |
| `ALTER` | 12 |
| `CLOSE` with `REEL`, `UNIT`, `LOCK` or `NO REWIND` | 12 |
| `SEARCH` | 11 |
| `CORRESPONDING` | 6 |
| `SELECT OPTIONAL` | 6 |
| `EXTERNAL` and `GLOBAL` | 5 |
| Switches, such as `UPSI-0` | 4 |
| `LINAGE` | 4 |

One is a mistake rather than something missing: `T (I +1)` has two subscripts, `I` and
`+1`, as there is no space after the sign. It is taken for `I + 1` (NC134A, NC139A).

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
