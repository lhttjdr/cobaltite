# When a copybook is not found (Micro Focus)

What to set so that Cobaltite finds the copybooks of an existing Micro Focus project: the letters of the names, the folders and the extensions.

Related: [where copybooks are looked for, by dialect, with the evidence](../dialects/compatibility/sources.md#where-copybooks-are-looked-for) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [rule files and `platform`](../execution/semantic-rules.md) · [all docs](../README.md)

**The most frequent case: the programs say `COPY custrec.` and the files are named in lower case, `custrec.cpy`. Set `FOLDCOPYNAME"LOWER"` for the whole project** ([how](#set-foldcopyname)). Without it, Micro Focus looks for `CUSTREC`.

## From the message to the setting

| The message has | Why | What to do |
| --- | --- | --- |
| `Missing copybook custrec; looked for as CUSTREC, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default … For files in lower case set FOLDCOPYNAME"LOWER"; …` | The file is in lower or mixed case, and on UNIX `CUSTREC` is another name | [Set `FOLDCOPYNAME"LOWER"`](#set-foldcopyname), or [write the name in quotation marks](#which-remedy) |
| `COPY custrec: the platform is not known …, and Micro Focus takes … on Windows … and none on UNIX …` | Nothing tells Cobaltite for which system the programs are, and it matters here | [Set the platform](#set-the-platform). For UNIX, also `FOLDCOPYNAME"LOWER"` if the file is in lower case |
| `Missing copybook "CustRec"` (with quotation marks) or `Missing copybook CUSTREC` alone | No file of this name in the folders looked in, with one of the extensions tried | Compare the letters with those of the file. For files in lower case, also with `COPY CUSTREC.` in upper case, [set `FOLDCOPYNAME"LOWER"`](#set-foldcopyname). Then [the folders](#folders) and [the extensions](#extensions) |
| `Missing copybook …; tried with the extensions of COPYEXT"cbl,CPY,", which DIALECT can set too` | `DIALECT"MF"` sets this `COPYEXT`, which has no `cpy` in lower case | [Write `COPYEXT` after `DIALECT`](#set-foldcopyname) |
| `only … is there, which is not taken: a name with a folder is looked for only in that folder …` | `COPY "sub/custrec.cpy"` is not looked for in the copybook paths or COBCPY | [A name with a folder](#a-name-with-a-folder) |
| `not supported: the option FOLDCOPYNAME, as it needs a value, …` | `FOLDCOPYNAME` without `"LOWER"` or `"UPPER"`, or with another value | [Write the value](#set-foldcopyname) |
| `… and … are both candidates …` or `it is … by one reading and … by the other …` | Two files fit, and the manuals do not tell which one Micro Focus takes | Write the extension in the program, shorten `COPYEXT`, or remove one of the files |
| `something is missing here: COPY …` from `run`, and no message about the copybook | Copybooks are not read at all, and [the program does not run without them](#a-copy-which-is-not-done-stops-the-program) | Give `--preprocess`; in a project remove `expand = false` |
| `something is missing here: COPY …` from `run`, behind a message about the copybook | The copybook was looked for and not taken | Correct what the message about the copybook says |
| `… was not read, so what … in is not known here` from `check` | Copybooks are not read at all, so some findings are uncertain. One message stands for all such statements of a file, wherever they are, also in text which is not understood and behind the place where the source could not be parsed | Give `--preprocess`; in a project remove `expand = false` |

To list all copybooks of a project which are not found, run `cobaltite export --project . -o out` and open `out/missing-copybooks.csv`.

## A COPY which is not done stops the program

**A program with a `COPY` whose text is not there does not run, wherever the `COPY` stands**: `run`, `compile`, `java` and `test` refuse it before anything is executed, in every dialect. It would be another program: here the item without its `VALUE`. The same holds for a `REPLACE` which was not done.

**Example.** `STATE.cbl` has the `VALUE` of an item in a copybook:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-STATE PIC X(4) COPY "VAL.CPY".
       PROCEDURE DIVISION.
           DISPLAY ORDER-STATE.
           GOBACK.
```

`VAL.CPY`, next to it:

```cobol
           VALUE "GOOD".
```

Without `--preprocess` copybooks are not read, and the program is refused:

```
cobaltite run --dialect MF STATE.cbl
```

```
STATE.cbl:5:32: something is missing here: COPY "VAL.CPY". (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)
```

With it, the program shows `GOOD`:

```
cobaltite run --dialect MF --preprocess STATE.cbl
```

**Who is affected.** These programs ran without the text and now stop:

| Program | It gave | What to do |
| --- | --- | --- |
| `COPY` behind a clause of a data description entry, as above, run without `--preprocess` or with `expand = false` | the item without what the copybook has, such as its `VALUE` or `OCCURS` | give `--preprocess`; in a project remove `expand = false` |
| the same with `--preprocess`, where the copybook is not found, copies itself or is refused | the same, with a message about the copybook | what that message says |
| `REPLACE` outside the sentences of the PROCEDURE DIVISION, or in a section of `USE FOR DEBUGGING` in a program without `WITH DEBUGGING MODE`, run without `--preprocess` | the text as it was before `REPLACE` | give `--preprocess`, or take the `REPLACE` out where it changes nothing. `REPLACE OFF` alone does not stop a program |
| `COPY` in such a section of `USE FOR DEBUGGING`, run without `--preprocess`, or with a copybook which is not found | the program, which does not execute the section | give `--preprocess`, or do what the message about the copybook says; or take the section out |
| `COPY` in a block of `EXEC SQL`, run without `--preprocess`, or with a copybook which is not found | the program, whose SQL had `COPY NOPE.` as text | with OpenESQL give `--preprocess` and the folder of the copybook; Pro\*COBOL and Db2 take no `COPY` there: [write the text in the block](input/procobol-options.md#procobol-exec-sql-in-replacing) |
| `++INCLUDE` in a comment line with `PANVALET"2"`, run without `--preprocess` | the program without the file | give `--preprocess`, or set `NOPANVALET-INCLUDES-IN-COMMENTS` where it is only a comment |

**`check` and `lint` go on, and tell once for each file that something was not read.** What the copybook could change is then uncertain and not a problem. With no certain problem left the exit status is 0; `check --json --for` ends with 1, as the program cannot run.

| Finding, in a program with such a `COPY` or `REPLACE` | Told as |
| --- | --- |
| the length of the item with the `COPY` in its entry | not told |
| a name which is not defined | uncertain: it may be in the copybook |
| a mistake in the order of the entries, such as a level 05 without a level 01, before the `COPY` | problem, exit status 1 |
| the same behind the `COPY` | uncertain |
| text of a data entry which is not understood ([source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)), in front of the `COPY` | problem, exit status 1 |
| the same in the entry of the `COPY` or behind it | uncertain, with the same words |
| the same behind a `REPLACE` which was not done, whether it stands alone before the entry or in an entry | uncertain, with the same words |
| a `PICTURE` of a group, or an item without a length, before or behind a `COPY` of the DATA DIVISION | uncertain |
| an item which is never used (`DAT010`), and others which need the whole program | not told |
| the program's `PROGRAM-ID` directly behind the `COPY`, without `IDENTIFICATION DIVISION` | not told: it is the program's name, also in `analyze` and `export`. Not after another division (as `ENVIRONMENT DIVISION` before it), and not for a prototype (`IS EXTERNAL`, `IS PROTOTYPE`), which keeps the result it had |
| a `COPY` directly before `IDENTIFICATION DIVISION` of a program without `PROGRAM-ID` | not a unit of its own: one program named by its file, not told, status 0 |

### Where a statement which was not read is told

**`check` and `lint` tell of every `COPY`, `REPLACE` and `EXEC SQL INCLUDE` which was not read, wherever it stands, in one message for each file**: the first one with its line, and the number of the others. `INCLUDE` of `SQLCA` and `SQLDA` does not count, as their items are known, nor do `-INC` and `++INCLUDE`: each has a message of its own, `not supported: -INC …, as its file was not included`. The message changes no exit status.

These two examples have the statement in a place where it is easily missed:

- `PRICE.cbl` cannot be parsed without the copybook:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRICE-STATE PIC X.
           88 IS-SET VALUE "A" COPY MORE.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

- `STOCK.cbl` has a `REPLACE` before an `FD`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK-FILE ASSIGN TO "stock.dat".
       DATA DIVISION.
       FILE SECTION.
       REPLACE ==:LEN:== BY ==4==.
       FD STOCK-FILE.
       01 STOCK-RECORD PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

```
cobaltite check --dialect MF PRICE.cbl
cobaltite check --dialect MF STOCK.cbl
```

```
PRICE.cbl: preprocessing: COPY MORE. in line 6 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
STOCK.cbl: preprocessing: REPLACE ==:LEN:== BY ==4==. in line 9 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
```

**Who is affected.** `check` and `lint` without `--preprocess`, or with `expand = false`, told nothing of the statement in these places:

| The statement | What is told now | What to do |
| --- | --- | --- |
| in a source which cannot be parsed (`PRICE.cbl`) | the message beside the error; exit status 1, as before | give `--preprocess` first: the missing text can be the reason for the error, as here |
| `REPLACE` before an `FD` or in text which is not understood (`STOCK.cbl`) | the message; exit status 0, as before | give `--preprocess`: without it `run` refuses the program |

### A COPY in a comment-entry

**In a comment-entry, as behind `AUTHOR.`, the word `COPY` is text for Micro Focus, IBM, ILE COBOL, GnuCOBOL, Fujitsu, RM/COBOL, NonStop and ISO 1985**: nothing is copied, and no command tells of a copybook. Without `--dialect` the same holds. It is a `COPY` statement with Micro Focus and `OSVS` or `DOSVS` (HRLHLHCOMP02, HRLHLHDDVS01), ACUCOBOL-GT, Hitachi and ISO from 2002 on. The pages are in [the design](../../design/copy-replace.md#decisions).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WRITER.
       AUTHOR. COPY WHO.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

This shows `RAN`, with a copybook `WHO` and without one:

```
cobaltite run --dialect IBM --preprocess WRITER.cbl
```

**Who is affected.** Programs with `--preprocess`, or in a project, for the dialects above other than Micro Focus:

| The copybook | It gave | Now | What to do |
| --- | --- | --- | --- |
| is there | its text was copied, also what it had behind the comment, such as other paragraphs or a division | it is not copied. A name which only the copybook described is not defined | write the `COPY` behind the comment-entry, on a line which begins in area A |
| is missing | the message `Missing copybook WHO` | no message | nothing |

With Micro Focus and `DOSVS` it is the other way round: the word was text, and now the copybook is copied, or told as missing. If it is only text, write the comment-entry without a `COPY` and a name.

## Which letters are looked for

**Micro Focus converts a name without quotation marks to upper case, and takes a name in quotation marks as it is written.** The same holds for the library of `COPY … OF lib`.

| In the program | Looked for, by default | With `FOLDCOPYNAME"LOWER"` | With `FOLDCOPYNAME"UPPER"` |
| --- | --- | --- | --- |
| `COPY custrec.` or `COPY CUSTREC.` | `CUSTREC` | `custrec` | `CUSTREC` |
| `COPY "CustRec".` | `CustRec` | `custrec` | `CUSTREC` |
| `COPY custrec OF lib.` | `CUSTREC` in the folder `LIB` | `custrec` in `lib` | `CUSTREC` in `LIB` |

Whether `CUSTREC` finds the file `custrec.cpy` depends on the platform of the programs, not on the computer Cobaltite runs on:

| Platform | `COPY custrec.` with the file `custrec.cpy` |
| --- | --- |
| `unix` | not found |
| not set | an error, **on Windows too**: Windows would find it, UNIX would not |
| `windows` | found; letters do not matter, and nothing has to be set |

A file with its name in upper case and its extension in lower case, `CUSTREC.cpy`, is found on every platform. `CUSTREC.CPY` needs `COPYEXT"CPY,CBL"` on UNIX and without a platform ([extensions](#extensions)).

## Which remedy

| Your files | Set |
| --- | --- |
| all in lower case | `FOLDCOPYNAME"LOWER"` for the project |
| all in upper case | for names without quotation marks nothing if the extension is in lower case (`CUSTREC.cpy`), and `COPYEXT"CPY,CBL"` for `CUSTREC.CPY` on UNIX and without a platform ([extensions](#extensions)); `FOLDCOPYNAME"UPPER"` if programs write them in quotation marks in lower case |
| in mixed case (`CustRec.cpy`), or some in upper and some in lower case | no `FOLDCOPYNAME`; write these names in quotation marks, exactly as the files: `COPY "CustRec".` |
| the programs are for Windows | [`platform = "windows"`](#set-the-platform) |

- `FOLDCOPYNAME` converts names in quotation marks too, with their folder and extension. With `"LOWER"`, `COPY "CustRec.cpy"` looks for `custrec.cpy` and does not find `CustRec.cpy`.
- Look first whether your build has it already. Cobaltite reads `cobol.dir` by itself. It does not read makefiles, scripts or the project files of the IDE: copy the directives from there.
- `EXEC SQL INCLUDE` does not follow `FOLDCOPYNAME`. For Pro\*COBOL its folders are those of [INCLUDE](input/procobol-options.md#procobol-include-option).

## Set FOLDCOPYNAME

It needs its value: `"LOWER"` or `"UPPER"`. `FOLDCOPYNAME` alone is refused. Give it in one of these places.

**Project file** `cobaltite.toml`, for a whole project (the best place):

```toml
[source]
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"']

[copybooks]
paths = ["copy"]
```

```
cobaltite check --project . src/PROG.cbl
```

**Command line**, without a project. The form with parentheses means the same and is the same in every shell ([values with spaces](input/README.md#quotation-marks-on-the-command-line)):

```
cobaltite check --dialect MF --rules unix.toml --preprocess -I copy --directives "FOLDCOPYNAME(LOWER)" src/PROG.cbl
```

**Directives file** `cobol.dir`, in the folder of the project, or without a project in the current folder:

```
FOLDCOPYNAME"LOWER"
```

**One program**, before its first line, with the `$` in column 7 (column 1 in free format):

```cobol
      $SET FOLDCOPYNAME"LOWER"
```

- What comes later wins: `cobol.dir`, then `cobaltite.toml` or the command line, then `$SET`.
- `DIALECT"…"` sets `FOLDCOPYNAME` and `COPYEXT` too: `DIALECT"MF"` to no conversion, those of the mainframe, such as `DIALECT"OSVS"`, to `"UPPER"`. Write yours after it. `DIALECT"MF"` sets `COPYEXT"cbl,CPY,"`, so on UNIX the files `.cpy` in lower case need `COPYEXT` as well as `FOLDCOPYNAME` (not before Server Express 4.0, where `DIALECT"MF"` does not set `COPYEXT`):

```toml
directives = ['DIALECT"MF"', 'FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl"']
```

- For some folders of a project, use an `[[override]]`. Its `directives` take the place of those of `[source]`, so repeat what these programs still need:

```toml
[[override]]
files = "src/old/**"
directives = ['FOLDCOPYNAME"UPPER"']
```

## Set the platform

The platform is in a rule file of your own, next to `cobaltite.toml`. Save this as `unix.toml`:

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

Name it with `rules = ["unix.toml"]` under `[source]`, or with `--rules unix.toml`. For programs for Windows write `platform = "windows"`.

Set the system for which the programs are compiled, not the one which makes the message go away: it also decides other things, such as the ends of lines in files, the exit status of [a run-time error](status.md#a-run-time-error-ends-with-255) and which of `__unix` and `__windows` is defined ([all of them](../execution/semantic-rules.md)). `platform = "unix"` also makes `CASE` the default for program names from level 16 and with `MF` alone ([the default on UNIX](program-names.md#the-default-on-unix)).

## Folders

A copybook whose name has no folder is looked for in this order. The first file found is taken.

| Version | 1st | 2nd | 3rd |
| --- | --- | --- | --- |
| 4.0 and later, and `MF` without a version | the folder of the main program | the copybook paths, in their order | the folders of COBCPY, in their order |
| 2.1 to 3.0 | the copybook paths | the folder of the main program | COBCPY |
| before 2.1 | the folder of the main program | the copybook paths and COBCPY; where these two have different files, the `COPY` is refused | |

**Cobaltite does not read COBCPY from the environment. Give it.**

| | Project (`[copybooks]`) | Command line |
| --- | --- | --- |
| Copybook paths | `paths = ["copy", "../shared/copy"]` | `-I copy -I ../shared/copy` |
| COBCPY | `cobcpy = ["copy", "../shared/copy"]` | `--cobcpy "$COBCPY"` |

- Relative folders are of the folder of the project, on the command line of the current folder.
- On UNIX a line `set COBCPY=…` in the `cobopt` or `COBOPT` of Micro Focus counts in place of the COBCPY given here, with a warning where the folders differ ([details](directives.md#cobol-dir-and-cobopt-by-version)).
- Folders below these are not searched. Give each folder which has copybooks.
- A folder in `paths` which does not exist is passed over without a message, so look for typing errors there. `-I` with such a folder is an error.
- A copybook which another copybook copies is looked for in the same folders, not next to the copybook.
- With `COPY custrec OF lib`, `lib` is a folder below the folder of the program and below each copybook path. It is not one below the folders of COBCPY.
- The directives `COPYPATH` and `COPYSEARCH` change the folders: [details](../dialects/compatibility/sources.md#cobcpy-and-copypath).
- With 11.0 and later, and `MF` without a version, `COPYDIR"folder"` adds a folder which is looked in before COBCPY and COPYPATH. It may stand in the source too:

```cobol
      $SET COPYDIR"copy/new"
```

- Write one `COPYDIR` for each folder. If the folder of the program or a copybook path has another file of the same name, the `COPY` is refused, as no page of Micro Focus tells which comes first (`it is … by one reading and … by the other`): remove one of the files, or give the folder of the other as COBCPY in place of a copybook path.

### A name with a folder

**`COPY "sub/custrec.cpy"` is looked for only in that folder**, seen from the current folder of the compiler (in a project the folder of the project) and from the folder of the main program. The copybook paths and COBCPY do not count. This holds from Object COBOL 4.1 (`MF:LEVEL-10`) on and for `MF` without a version. Before it (`MF:COBOL-3.2`, `MF:LEVEL-1` to `MF:LEVEL-9`) they are looked in after that folder ([details](../dialects/compatibility/sources.md#cobcpy-and-copypath)).

- If the build compiles in a folder from which `sub` is found, put `cobaltite.toml` in that folder; without a project, run Cobaltite from there. The programs stay as they are.
- Else change the `COPY`, as in the example below.
- `\` parts folders only with `platform = "windows"`; `/` always does.

**Example: the folder is only under a copybook path.** `paths = ["copy"]` (or `-I copy`) does not find `SUB/BOOK` here, and the message names `copy/SUB/BOOK.cpy`:

```
project/cobaltite.toml
project/src/PROG.cbl         COPY "SUB/BOOK".
project/copy/SUB/BOOK.cpy
```

Make the folder the library of the `COPY`. A library is looked for below each copybook path, so `paths = ["copy"]` stays as it is:

```cobol
           COPY BOOK OF "SUB".
```

Or, if the programs must not change, run Cobaltite without a project from the folder which has `SUB`:

```
cd project/copy
cobaltite check --dialect MF --rules ../unix.toml --preprocess ../src/PROG.cbl
```

- The library is not looked for below the folders of COBCPY. If `copy` is in `cobcpy`, move it to `paths`.
- With `FOLDCOPYNAME"LOWER"` the folder is converted too: both forms then look for `sub/book`.

## Extensions

A name with an extension, `COPY "custrec.cpy"`, is only that file. For a name without one, the extensions of the directive `COPYEXT` are tried in turn.

| Platform | Without `COPYEXT` |
| --- | --- |
| `unix` | none, `.cbl`, `.cpy` |
| `windows` | `.cbl`, `.cpy`; letters do not matter |
| not set | both; they have to find the same file |

**On UNIX, set `COPYEXT` for files such as `custrec.CPY` or `custrec.inc`:** the letters of the extension count too, and `FOLDCOPYNAME` does not change the extensions of `COPYEXT`.

```toml
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,CPY,inc"']
```

- Only the extensions of the list are tried. An empty one, as in `COPYEXT",cbl,cpy"`, is the name without an extension.
- `extensions` of `[copybooks]` in `cobaltite.toml` does not count for `COPY` of Micro Focus.

## COPY of the standard of 1968: OLDCOPY

**With `OLDCOPY`, the first entry of the copybook takes the place of `01 name COPY member` or `77 name COPY member`, and keeps the name before `COPY`.** Programs of OS/VS COBOL (`LANGLVL(1)`) are written so. Outside data description entries `COPY` is as without the directive.

```cobol
      $SET OLDCOPY
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRODUCT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT-CODE COPY COPYPROD.
       PROCEDURE DIVISION.
           DISPLAY PRODUCT-CODE.
           GOBACK.
```

`COPYPROD.cpy`:

```cobol
       01 PROD-CD.
          05 ITEM-NAME PIC X(5) VALUE "SCREW".
          05 ITEM-NUMBER PIC 9(5) VALUE 35.
```

```
cobaltite run --dialect MF --preprocess PRODUCT.cbl
```

It shows `SCREW00035`. `PRODUCT-CODE` has the items of `PROD-CD`, and `PROD-CD` is not defined.

- Set it with `$SET OLDCOPY` before the entries, with `--directives OLDCOPY`, or in a project with `directives = ['OLDCOPY']`. It counts up to `$SET NOOLDCOPY`. A `DIALECT` turns it off, so write it behind that.
- `REPLACING` is done first, with the names as they are in the copybook. A phrase which takes the first entry away, `REPLACING ==01 OLD== BY == ==`, is for programs without `OLDCOPY`.
- The names in the copybook which refer to its first entry do not change. For `DEPENDING ON N OF OLD`, write `REPLACING OLD BY` and your name.
- For Pro\*COBOL the description of such an item is in a copybook, so it cannot be a host variable ([EXEC SQL and COPY](input/procobol-options.md#procobol-exec-sql-in-copy)).

**Who is affected.** Without `OLDCOPY` nothing changes. A program with `OLDCOPY` which has only these two forms runs. In the cases below the manuals do not tell the result, or it is not done yet. The program is then refused with a message that begins `not supported: COPY M with OLDCOPY`:

| The message has | The entry | The copybook `M` begins with | Write |
| --- | --- | --- | --- |
| `no page tells whether it replaces an entry of level 05 or goes on with it` | `05 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `05 X COPY M.` `$SET OLDCOPY` |
| `it is in the Screen Section` | `01 S COPY M.` | `01 OLD.` `05 LINE 1 VALUE "s".` | `$SET NOOLDCOPY` `01 S COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `a report group, not yet` | `01 D COPY M.` | `01 OLD TYPE DETAIL LINE PLUS 1.` `05 COLUMN 1 PIC X VALUE "x".` | `$SET NOOLDCOPY` `01 D COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry of level 01 before it has no data-name` | `01 COPY M.` | `NAMED PIC X(5).` | `$SET NOOLDCOPY` `01 COPY M.` `$SET OLDCOPY` |
| `the entry before it has REDEFINES` | `01 X REDEFINES Y COPY M.` | `01 OLD.` `05 R PIC X(4).` | `$SET NOOLDCOPY` `01 X REDEFINES Y COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry before it has more than its level-number and its data-name` | `01 X PIC X(4) COPY M.` | `VALUE "abcd".` | `$SET NOOLDCOPY` `01 X PIC X(4) COPY M.` `$SET OLDCOPY` |
| `the copybook begins with COPY ELEM, not with an entry` | `01 X COPY M.` | `COPY ELEM.` | `01 X COPY ELEM.` |
| `the copybook begins with PIC, not with a data description entry` | `01 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M.` `$SET OLDCOPY` |
| `after REPLACING the copybook begins with PIC` | `01 X COPY M REPLACING ==01 OLD== BY == ==.` | `01 OLD PIC X(5).` | `01 X COPY M.` |
| `the copybook begins with an entry of level 05, not 01 or 77` | `01 X COPY M.` | `05 F PIC X(5).` | `01 X.` `COPY M.` |
| `the entry has level 77, that of the copybook 01 and items below it` | `77 X COPY M.` | `01 OLD.` `05 F PIC X(5).` | `01 X COPY M.` |
| `the first entry of the copybook has no data-name` | `01 X COPY M.` | `01 FILLER PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M REPLACING ==01 FILLER== BY == ==.` `$SET OLDCOPY` |

The last column takes the place of the entry; each part is a line of its own. A `COPY` with `PREFIXING`, `SUFFIXING` or `JOINING` cannot have `REPLACING` too: take the level-number and the name out of the copybook then, as the message says.

## A complete project

Programs for UNIX in `src`, copybooks in lower case in `copy` and `../shared/copy`, some with the extension `.inc`; `unix.toml` as [above](#set-the-platform):

```toml
[project]
sources = ["src"]

[source]
format = "fixed"
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl,inc"']

[copybooks]
paths = ["copy", "../shared/copy"]
```

**One `cobaltite.toml` serves every command**: `check`, `lint`, `run`, `java`, `compile`, `export`, `find` and `analyze`, all with `--project <folder>`, the language server and the desktop application. With `--project`, options such as `--directives`, `--rules` and `-I` are refused: write them in the file.

In the output of `--json` a copybook which is not found is a diagnostic with the `id` `check.preprocessing.problem` and the same text ([json](json.md)).
