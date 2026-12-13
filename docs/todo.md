# To do

## Find dynamic SQL by executing the program

The picture of the data flow finds the tables of dynamic SQL from the program
text alone (`crates/koopa-semantics/src/texts.rs`): from literals, MOVE, STRING
and groups. What comes from elsewhere stays a `?`, so a table of which the name
is read from a file or a table is not known.

With given input the program could be executed up to each PREPARE and EXECUTE
IMMEDIATE, where the whole text is in the variable.

The interpreter (`koopa-interp`) already supports STRING, reading files, and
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

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](gnucobol-layout.md).
Still open:

- `OCCURS DEPENDING ON` is not compared with the compiler.
- `-std=ibm`, `-std=mf` and others store binary items in other sizes. There is
  no option for them, nor for 32-bit.
- "GnuCOBOL (64-bit)" is in the compiler list of the desktop application, but nobody
  has selected it there and looked at the layouts yet.

## Small gaps of the command line and the desktop application

- Built-in copybooks only work in the desktop application, not in the command line.
- The desktop application cannot be started with a file to open. This was the only
  feature of the Java version which seemed worth adding; its debug window and log
  levels did not.
- [gui-features.md](gui-features.md) is out of date.

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` and intrinsic functions.
- More than one record layout in use for a file, as for header and detail lines.
- Indexed and relative files, and `SORT`. The interpreter has them, or is
  getting them; `koopa-java` refuses them by their `SELECT` and `SD`.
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
