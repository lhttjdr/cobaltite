# Versions and what is supported

State of 13 December 2026. What is marked as *in progress* is not in the main
branch yet. The [README](../README.md) has a summary.

| Sign | Meaning |
| --- | --- |
| ✔ | supported |
| ◐ | in part; for a version: supported, but by the rules of another version or an incomplete list, so it may be off |
| ✘ | not supported |
| ⏳ | in progress |
| – | does not apply |

## Dialects and versions

Look up your compiler and its version. A version cannot be chosen yet: all those
of a dialect get the same rules, which come from the versions with a source in
the table. Programs for the others are parsed all the same, and text which the
grammar does not know is skipped and reported. The versions are not all there are.

- **Syntax after**: where our knowledge of its syntax comes from; *nothing* if we
  did not look at that version.
- **Strict mode**: warnings about syntax which the dialect does not have.
- **Reserved words**: strict mode also reports names which are reserved.
- **Layouts**: offset and length of data items.
- **Compared**: with the results of the compiler itself.

| Dialect | Version | Syntax after | Strict mode | Reserved words | Layouts | Compared |
| --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | |
| Enterprise COBOL for z/OS | 3.x, 4.1 | nothing | ◐ | ◐ | ◐ | ✘ |
| `IBM` | 4.2 | manual | ✔ | ◐ | ✔ | ✘ |
| | 5.x, 6.1 to 6.3 | nothing | ◐ | ◐ | ◐ | ✘ |
| | 6.4 | manual, in part | ✔ | ✔ | ✔ | ✘ |
| ILE COBOL | IBM i 7.3 | manual | ✔ | ✔ | ✘ | ✘ |
| `ILE` | others | nothing | ◐ | ◐ | ✘ | ✘ |
| OS/VS COBOL, VS COBOL II | | single clauses | ✘ | ✘ | ✘ | ✘ |
| **Micro Focus** | | | | | | |
| Micro Focus COBOL | Net Express, Server Express | manual, in part ¹ | ◐ | ✘ | ✔ | ✘ |
| `MF` | Visual COBOL, Enterprise Developer | manual, in part ¹ | ◐ | ✘ | ◐ | ✘ |
| ACUCOBOL-GT | 6 | manual, in part ¹ | ◐ | ✘ | ✘ | ✘ |
| `ACU` | others | nothing | ◐ | ✘ | ✘ | ✘ |
| RM/COBOL, `RM` | not noted ² | manual, in part ¹ | ◐ | ✘ | ✘ | ✘ |
| **Fujitsu** | | | | | | |
| NetCOBOL, `FUJITSU`, `FUJITSU64` | not noted ² | manual | ✔ | ✘ | ✔ | ✘ |
| NetCOBOL for .NET | | single clauses | ✘ | ✘ | ✘ | ✘ |
| **Hitachi** | | | | | | |
| COBOL2002, `HITACHI`, `HITACHI64` | not noted ² | manual | ✔ | ✘ | ✔ | ✘ |
| **HP** | | | | | | |
| NonStop COBOL | TNS/E | manual | ✔ | ✔ | ✘ | ✘ |
| `TANDEM` | TNS, TNS/X | nothing | ◐ | ◐ | ✘ | ✘ |
| **Open source** | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1, GnuCOBOL 2.0 | manual, in part | ◐ | ◐ | ◐ | ✘ |
| `GC` | 3.2 | manual and compiler | ✔ | ✔ | ✔ | ✔ ³ |
| | others | nothing | ◐ | ◐ | ◐ | ✘ |
| **Standard** | | | | | | |
| ISO COBOL | 1968, 1974 | nothing | ✘ | ✘ | – | – |
| `ISO` | 1985 | NIST test suite | ◐ ⏳ | ✘ ⏳ | – | – |
| | 2002 | draft of a later one, in part | ◐ ⏳ | ✘ ⏳ | – | – |
| | 2014 | draft, in part | ◐ ⏳ | ✘ ⏳ | – | – |
| | 2023 | published lists of changes | ◐ ⏳ | ✘ | – | – |

`IBM` and the like is what `--dialect` takes.

¹ The rest is common knowledge, so there are fewer warnings than there should be.

² The manuals are, for RM/COBOL: Language Reference Manual, second edition, and the
Syntax Summary of Micro Focus; for Fujitsu: COBOL文法書 (B1WD-1361) and ユーザーズガイド
(B1WD-3698); for Hitachi: 言語 拡張仕様編 (3021-3-605-60) and 使用の手引.

³ With its default configuration, 64-bit. Not with `-std=ibm`, `-std=mf` and
others, which store binary items in other sizes.

### More on record layouts

| | IBM | Micro Focus | Fujitsu | Hitachi | GnuCOBOL |
| --- | --- | --- | --- | --- | --- |
| 32-bit | ✔ (31-bit) | ✔ | ✔ | ✔ | ✘ |
| 64-bit | ✘ | ✘ | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✘ ⁴ | ✔ | ✘ ⁴ | ✔ |
| `USAGE BIT` | – | ✘ | ✔ | ✔ | ✔ |

⁴ Such items are reported as uncertain, and have no offset.

### What does not depend on the dialect

- Names, flow of control and use of data are found for all dialects.
- Projects and the desktop application offer the dialects with record layouts.

Programs are executed by the rules of IBM or GnuCOBOL only, see
[below](#executing-programs).

### Products which programs use

| Product | Version | What comes from it |
| --- | --- | --- |
| CICS Transaction Server | 5.2 | the commands |
| Language Environment | z/OS 1.13 | the symbolic feedback codes |
| Hitachi HiRDB | 10 | SQLCA, SQLDA, SQLCSNA |
| Db2 for z/OS, Oracle Pro\*COBOL, IBM MQ, OpenTP1 | we did not note it | copybooks, and what the precompilers make of items |

## Features

| Feature | Command line | Desktop application |
| --- | --- | --- |
| Syntax tree, XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| Statistics per file | `batch` | ✔ overview, export to CSV |
| Text which is not known to the grammar | `unknown` | ✔ |
| Syntax which not all dialects have | `dialects` | ✘ |
| Strict mode | `--strict` | ✔ |
| `COPY`, `REPLACE`, `EXEC SQL INCLUDE` | `--preprocess` | ✔ |
| Variables for conditional compilation | `-D` | ✘ |
| Built-in copybooks | ✘ | ✔ |
| Record layouts | `layout` | ✔ |
| Undefined and ambiguous names, wrong data descriptions | `check` | ✔ |
| Code which is never executed | `check` | ✔ |
| Values never used, items without a value | `check` | ✔ |
| Calls between programs | `check` with several files | ✔ in projects |
| Items and constants of the wrong type or length | `check` | ✔ |
| Flow of control | `flow`, as text | ✔ as a diagram |
| Where items are set and used | `uses` | ◐ references, without telling which |
| Flow of data to files, tables, screens and programs | ✘ | ✔ as a diagram |
| Definitions, references, search in a project | ✘ | ✔ |
| Executing programs | `run`, `ir` | ✘ |
| Translating to Java | ◐ `java` | ✘ |
| Editing sources | – | ✘ |

## Source formats and embedded languages

| | State |
| --- | --- |
| Fixed, free, variable, TANDEM format | ✔ |
| Other formats, such as COBOLX of GnuCOBOL | ✘ |
| Conditional compilation: `>>IF`, `>>EVALUATE`, `$IF` | ✔ |
| `EXEC SQL` | ◐ common statements; the rest is skipped |
| `EXEC CICS` | ✔ commands and their options; EIB fields |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ a call like any other; its segments are not known |
| `EXEC HTML` and others | ◐ the text is kept, and not looked into |

## Executing programs

`koopa run` refuses a program with anything which is not supported. It follows the
rules of `--dialect IBM`, the default, or `--dialect GC`, and refuses the other
dialects. Those of IBM are from its manuals; those of GnuCOBOL are what cobc 3.2
does with its default configuration. Where the two differ is listed in
[rules.rs](../crates/koopa-ir/src/rules.rs). Invalid numbers and subscripts out
of range end the program with an error for both, and so does a file of `USING` or
`GIVING` which cannot be read or written.

For indexed and relative files some things of cobc 3.2 are taken for mistakes, and
not followed: a sequential `DELETE` or `REWRITE` of a relative file goes by the
`RELATIVE KEY` and not by the record which was read, `REWRITE` makes a relative
record which is not there, a sequential `REWRITE` fails with 22 if the file has
alternate keys, and `GIVING` writes all records to the same number of a relative
file with `ACCESS DYNAMIC`.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET` | ✔ |
| `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` with `ROUNDED`, `ON SIZE ERROR` | ✔ |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `CONTINUE`, `STOP RUN`, `GOBACK` | ✔ |
| `STRING`, `UNSTRING`, `INSPECT` | ✔ |
| `DISPLAY` | ✔ |
| `CALL`, `CANCEL`, nested programs, `LOCAL-STORAGE` | ✔ between the given sources |
| `CALL` with `BY VALUE` or `RETURNING` | ✘ |
| Sequential and `LINE SEQUENTIAL` files, records of different lengths, `FILE STATUS` | ✔ |
| Indexed files, with alternate keys | ✔ kept as sequential files; those of other products are not read |
| Relative files | ✔ kept as GnuCOBOL does it |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ |
| `SORT` for tables, `COLLATING SEQUENCE`, `SORT-RETURN` | ✘ |
| `OPTIONAL` files, `READ PREVIOUS`, locks | ✘ |
| Declaratives, reports | ✘ |
| `ACCEPT` from the standard input, the date and the time | ✔ |
| Screens, `ACCEPT` from the environment | ✘ |
| Intrinsic functions for characters, dates, integers, `NUMVAL`, `SUM`, `MAX` and the like | ✔ |
| Other intrinsic functions, such as `SQRT` | ✘ |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items | ✔ |
| `COMP-1`, `COMP-2`, national items, pointers | ✘ |
| `OCCURS DEPENDING ON` at the end of a group | ✔ |
| `OCCURS DEPENDING ON` with something after it or within a table | ✘ |
| `EXTERNAL` and `GLOBAL` data | ✘ |
| `EXEC SQL`, `EXEC CICS`, `EXEC DLI` | ✘ |
| `XML` and `JSON` statements, object-oriented COBOL | ✘ |

## Translating to Java

`koopa java` makes a class of each program, for Java 17 or later, and refuses a
program with anything which is not supported. It only follows the rules of
`--dialect IBM`.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET`, arithmetic with `ROUNDED` and `ON SIZE ERROR` | ✔ |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `STOP RUN`, `DISPLAY` | ✔ |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items, tables | ✔ |
| `REDEFINES` | ◐ if only one of the items is used, or it gives a table its values |
| Groups used as a whole | ◐ spaces in a number become zeros, and anything else which is not a number ends the program |
| `CALL`, `CANCEL`, `LINKAGE SECTION` | ◐ for the programs given together, by literal names, and without recursion; what is passed cannot overlap |
| `SEQUENTIAL` and `LINE SEQUENTIAL` files | ◐ with one record layout in use for each file |
| `INDEXED` and `RELATIVE` files, `SORT`, `RECORD VARYING ... DEPENDING ON` | ✘ |
| Nested programs, `LOCAL-STORAGE SECTION` | ✘ |
| `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT`, intrinsic functions | ✘ |
| `OCCURS DEPENDING ON` for a group used as a whole, `RENAMES` | ✘ |

Two things are not defined in COBOL, and can differ from `koopa run`: what is in
an item without `VALUE`, and a `PERFORM` which is executed again before it has
come back. A note tells of the second.

## What it was compared with

| What | With | Result |
| --- | --- | --- |
| Syntax trees | Koopa in Java, on the COBOL 85 test suite | the same, except for noted corrections |
| Strict mode for `GC` | GnuCOBOL 3.2, on its own test suite | objects to 7 of the programs which it compiles |
| Record layouts for `GC` | GnuCOBOL 3.2, 12,266 items of random records | no differences |
| Where items are used | `cobc -Xref`, 423 programs of the NIST suite | about 97 % of 129,223 references the same; the rest was sampled |
| Executing programs for `GC` | GnuCOBOL 3.2, 160 random programs with arithmetic and strings | 26,319 lines of output, no differences; leaves out mistakes of GnuCOBOL, see [fuzz_cobc.rs](../crates/koopa-interp/examples/fuzz_cobc.rs) |
| Indexed and relative files, `SORT` and `MERGE` for `GC` | GnuCOBOL 3.2, 8 programs written for it | the same, except for the mistakes named above and what is not defined |
| Executing programs for `IBM` | GnuCOBOL 3.2 with `-std=ibm`, the same kind of programs | the same where the two have the same rules; not compared with a compiler of IBM |
| Translating to Java | `koopa run`, 1,300 random programs with arithmetic and `MOVE`, 1,900 with `PERFORM` and `GO TO`, 200 with records, `CALL` and files | the same; where a `PERFORM` is executed again before it has come back, the same as GnuCOBOL 3.2 |

## Platforms

| | Command line | Desktop application |
| --- | --- | --- |
| Windows 11, x64 | ✔ | ✔ |
| Linux | not tried | not tried |
| macOS | not tried | not tried |
