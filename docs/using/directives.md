# When a directive is refused (Micro Focus)

What to change or set when Cobaltite refuses a program because of a directive, because of a value which the directive does not have in the version which is set, because a directive is missing whose default the manuals do not settle, or because of a file of directives which may count.

Also here:

- a record which gets another length by a directive: [`COMP-1` groups with `DIALECT"ACU"`](#comp-1-groups-with-dialectacu);
- [the record after a `WRITE` with `FDCLEAR`](#the-record-after-a-write-with-fdclear);
- an `IF` which ends at [`READY TRACE.` on a line of its own](#ready-trace-reset-trace-and-enter-on-a-line-of-their-own).

And the [conditions of `$IF` and `>>IF`](#conditions-of-if-and-if), which take the branch the manual names or are refused.

Related: [effects of the directives](../dialects/compatibility/option-effects.md) · [differences between the versions](../dialects/dialect-versions.md) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [all docs](../README.md)

**The program is refused before it runs, and nothing of it is executed.** A message with a code, [`UDI007`](#pic-n-and-pic-g-without-dbcs), [`UDI073` or `UDI074`](#values-which-came-with-a-later-version), can be accepted, and the program then runs with a warning; so can `UDI030`, `UDI078` and `UDI079` of the files of [`INDD` and `OUTDD`](#dialects-of-the-mainframe), the last two of which come up only while the program runs, and [`UDI084`](#the-order-of-characters-with-nativeebcdic), which does so too. No level of `--unspecified` accepts the others: the manuals settle them, no page tells what happens ([dialects of the mainframe](#dialects-of-the-mainframe)), or you choose the file ([several folders](#cobdir-with-several-folders), [the version](#cobol-dir-and-cobopt-by-version), [`directives.mf`](#directives-mf)).

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | With `ODOSLIDE` the items after the table move, and a boolean data item cannot | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | The table itself holds boolean data items | [Give what comes after the table a record of its own](#odoslide-with-boolean-data-items) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | From 5.0 on the table cannot come after a boolean data item either | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | The version which is set is before 3.0 | [Set the version, or leave out the value](#values-which-came-with-a-later-version) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | No page tells whether the version which is set has the value | [Set the version, leave out the value, or accept `UDI073`](#values-which-came-with-a-later-version) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | No page tells whether the version which is set has the value | [Set the version, take the directive away, or accept `UDI074`](#values-which-came-with-a-later-version) |
| `… on UNIX the page of DBCS gives NODBCS as the default … give DBCS or NODBCS in the program … (UDI007 …` | A program for UNIX has `PIC N`, `PIC G` or a DBCS literal, and neither `DBCS` nor `NODBCS` | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… the page of DBCS of … gives NODBCS as the default on every platform … give DBCS or NODBCS in the program … (UDI007 …` | The same with 2.1 to 4.0 or levels 8 to 10, on Windows too, and with level 11 on Windows | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX …, and the rules do not tell the platform …` | The same, and nothing tells Cobaltite for which system the program is | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs), or [set the platform](copybooks.md#set-the-platform) |
| `… DBCS"3" is not the default up to level 7 … give DBCS or NODBCS in the program, DBCS"3" if it is to have PIC N, PIC G and DBCS literals` | The same with a version up to level 7, on Windows too | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… NODBCS is in effect, the default on UNIX at level 11 … give DBCS"3" in the program` | The same for UNIX with Server Express 2.0 or 2.2, where `NODBCS` is the default | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… at level 11 NODBCS is the default on UNIX …, and the rules do not tell the platform: give DBCS"3" in the program …` | The same at level 11, and nothing tells Cobaltite for which system the program is. `DBCS"3"` is the default on neither | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobol.dir is looked for in each of them …` | `COBDIR` is a list, and a folder of it has `etc/cobol.dir` | [Put the file in the current folder, or set `COBDIR` to one folder](#cobdir-with-several-folders) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobopt is looked for in each of them …` | The same with `etc/cobopt`, for UNIX | [Set `COBDIR` to one folder](#cobdir-with-several-folders) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether the file of directives … is looked for in each of them …` | `USE` or `DIRECTIVES` names a file which is only in a folder of the list | [Put the file in the current folder, or give its whole path](#cobdir-with-several-folders) |
| `not supported: … is there, but no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc …` | `cobol.dir` is in the folder of `COBDIR` itself, where older compilers look, and no version is set | [Set the version](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc: …` | The version is one whose manual was not found | [Put the file in the current folder](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | `MF:VC-2.3` is set, and a `cobol.dir` is in `etc` | [Put the file which counts in the current folder](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | `cobopt` is in the folder of `COBDIR` itself, for UNIX, and no version is set | [Set the version](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | The version is one whose manual was not found, for UNIX | [Give the file with `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `not supported: … gives directives for …, but neither it nor one in a folder above is marked @root …` | `directives.mf` has directives for the source, and no file on the way up has `@root` | [Write `@root` in the uppermost one](#directives-mf) |
| `not supported: …directives.mf, line …: …, or give the directives with --directives, …` | A line of `directives.mf` counts for the source, and the pages do not tell what it means | [Write what the message names](#directives-mf) |
| `directives.mf gives … other directives than …: they are taken once for all the sources given …` | Sources given together match other patterns | [Give them separately, or in a project](#directives-mf) |
| `not supported: … has the line …, but …, and no page tells what cob makes of that …` | A copybook is looked for in COBCPY, and the last line `set COBCPY=…` of `cobopt` or `COBOPT` has a `$`, quotes, a space or a second variable | [Write the folders themselves, one variable a line](#cobol-dir-and-cobopt-by-version) |
| `not supported: … has the line …, and no page tells whether cob, which has read its files by then, reads others by the new value …` | A line of `cobopt` sets `COBDIR` or `COBOPT` | [Take it out, and set it in the environment](#cobol-dir-and-cobopt-by-version) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` has a path, and there is no such file | [Correct `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `warning: … has the line …, so the folders of COBCPY are …, not those of …` | `cobopt` or `COBOPT` sets other folders for COBCPY than `--cobcpy` or `cobaltite.toml`, and its line counts | [Take one of the two out](#cobol-dir-and-cobopt-by-version) |
| `not supported: the option COPYPATH…, with a : in its list, which parts the folders on UNIX alone …` | Colons part the folders of `COPYPATH` only for UNIX, from 10.0 on | [Write `;` between the folders](../dialects/compatibility/sources.md#cobcpy-and-copypath), or [set the platform](copybooks.md#set-the-platform) |
| `not supported: DISPLAY without UPON with OUTDD"SYSOUT 121 R", with which it writes to a file … (UDI030 …` | `DIALECT"ENTCOBOL"` and the other dialects of the mainframe set `OUTDD`: a `DISPLAY` then writes to a file, not to the terminal, and no manual lays out the records which they set | [Write `NOOUTDD`, or `OUTDD` with lines of text, after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: ACCEPT AMOUNT at the end of the file SYSIN, which it reads by INDD … (UDI078 …`, or `opening SYSIN …` | `DIALECT"ENTCOBOL"` and the other dialects of the mainframe set `INDD`: `ACCEPT` reads the file `SYSIN`, not the terminal. The file is not there, or it has no more records | [Give the file, or write `NOINDD` after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT"COBOL370" of this release sets … (UDI075 …` | From 2.1 to 2.2 Update 1 some of these dialects set `STICKY-LINKAGE` without its value | [Write `STICKY-LINKAGE"1"` or `"2"` after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: …, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC …` | With `LEVEL78-PREC` no page tells whether `AND` or `+` comes first | [Put parentheses around the part which comes first](#operators-of-level-78-with-level78-prec) |
| `a subscript of … is …: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too …` | The program has `NOBOUND`, or a directive which sets it, and the subscript leads outside the table | [Correct the subscript, or see what the directives do](table-bounds.md) |
| `not supported: opening …, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3" …` | `IDXFORMAT` or `FILETYPE` comes between the `SELECT` and the `OPEN` | [Set it before the `SELECT`](#directives-in-the-middle-of-a-program) |
| `not supported: opening …, an indexed file, whose SELECT has KEYCHECK and this statement NOKEYCHECK …` | `KEYCHECK` or `NOKEYCHECK` comes between the `SELECT` and the statement which opens the file | [Set it before the `SELECT`](#directives-in-the-middle-of-a-program) |
| `not supported: … with SWITCH-TYPE"2", as … is used with SWITCH-TYPE"1": a program has one kind of switches here …` | Statements before and behind a `SWITCH-TYPE` with another value use a switch, and a program has one kind of switches here | [Set it before the first of them, or behind the last](#directives-in-the-middle-of-a-program) |
| `not supported: the option …, which is not before the first line of COBOL code …` | The directive has to stand before `IDENTIFICATION DIVISION`, also where it changes nothing | [Move the line, or take it out](#directives-in-the-middle-of-a-program) |
| `not supported: the option …, which is not before a program: its page lets it be in any $SET …` | `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64` are one for the whole program here. A directive which changes nothing is accepted, as `$SET CASE` inside a program where `CASE` is the default (UNIX from level 16, [program names](program-names.md#the-default-on-unix)) | [Set it before the program](#directives-in-the-middle-of-a-program), if it is for the whole program. Where `CASE` is the default on UNIX from level 16, `NOCASE` before the program or outside it wins over the default |
| `not supported: …, a COMP-6 item of 11 digits or more with COMP-6"1" …` | A null byte is before such an item, and no page tells whether it counts in a table, in the record of a file, or where the item redefines one of another kind | Take `COMP-6"1"` away if the data is packed decimal; else put the item into a group: `05 T OCCURS 2.` with `10 A PIC 9(11) COMP-6.` in it |
| `not supported: …, with SYNCHRONIZED and MFSYNC"4", as its page has only the boundaries of items of 2, 4 and 8 bytes …` | An item with `SYNC` has another size, such as 3 bytes | Give the item a size of 2, 4 or 8 bytes, or take `SYNC` away: `NOMFSYNC` does the same for all |
| `not supported: …, with SYNCHRONIZED and ACUSYNC, … (UDI081 …` | With `ACUSYNC` no page tells the boundary of an item of more than 8 bytes, of one with a lower `MFSYNC`, or of one which redefines an item beside that boundary | [Write `MFSYNC"8"`, or the filler as an item](#sync-with-acusync) |
| `not supported: … as a number here, as … (UDI083 …` | A `b""` literal is a number by default, and no page tells how many digits it has | [Write `BINLIT"BOOLEAN"`, or move it to a numeric item first](#binary-literals-and-binlit) |
| `not supported: the order of … and … with NATIVE"EBCDIC", as no page gives … one place … (UDI084 …` | A character without a place in the order of EBCDIC, such as `[` or a kanji, decides a comparison or a sort | [Accept `UDI084`, or take the order of ASCII](#the-order-of-characters-with-nativeebcdic) |
| `not supported: the order of characters of …, which is …, with NATIVE"EBCDIC": only STANDARD-1, STANDARD-2 and ASCII are done with it so far; …` | An alphabet orders the characters, or is in `CODE-SET`, beside `NATIVE"EBCDIC"` | [Do what the message says](#the-order-of-characters-with-nativeebcdic) |
| `not supported: the … with NATIVE"EBCDIC", as its … goes by the native order …` | A class has `THRU` or a number, or a symbolic character has no `IN` | [Write the characters, or the number in ASCII](#the-order-of-characters-with-nativeebcdic) |
| `the special register CURRENT-DATE is "valid only as the sending area of a MOVE statement" …` | The register is not what a `MOVE` sends | [Move it to an item, and use that](#the-special-register-current-date) |
| `not supported: the special register CURRENT-DATE with the directive CURRENT-DATE"MMDDYYYY" … (UDI082 …` | Server Express 2.0 and 2.2 have years of four digits, and no page tells the 8 characters | [Use `FUNCTION CURRENT-DATE`](#the-special-register-current-date) |
| `not supported: CALL of …, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to … (UDI080 …` | The word of `PROGRAM-ID` is longer than what counts, and is cut; the text of a literal or of an item is not | [Call the program by the cut name](#names-longer-than-identifierlen) |
| `not supported: the word …, of which only … count with IDENTIFIERLEN"…": the last of them is within a character …` | A name with characters of several bytes, such as kanji, is longer than what counts, and the limit falls within one of them | [Shorten the name, or set a longer `IDENTIFIERLEN`](#names-longer-than-identifierlen) |

## ODOSLIDE with boolean data items

**A program is affected if it has `ODOSLIDE` and a record with both a variable-length table (`OCCURS … DEPENDING ON`) and a boolean data item (`PIC 1`).** Without `ODOSLIDE`, the default, such a record is taken. This program is refused:

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **Remedy at every version:** take the boolean data item out of the record and give it one of its own:

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **Up to 4.0** the boolean data item can also stand before the table in the same record. From 5.0 on, and with `MF` without a version, that is refused too.
- **Without `ODOSLIDE`:** if the program does not need the items after the table to move, take the directive away or write

```
      $SET NOODOSLIDE
```

  Each item then stays where it is with the greatest number of elements. That changes the layout of the record: do not do it if the record is written to a file or passed to a program which expects the shorter one.

## A count item after a variable-length table

**The item after `DEPENDING ON` must have a fixed place: not after another variable-length table in its record, and not between the start of its own table and the end of the record.** `check` tells it for this program, which runs:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOTES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ITEMS-USED PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE PIC X OCCURS 1 TO 3 DEPENDING ON ITEMS-USED.
          05 NOTES-USED PIC 9 VALUE 1.
          05 NOTE-CODE PIC X OCCURS 1 TO 4 DEPENDING ON NOTES-USED.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite check --dialect MF NOTES.cbl
```

```
uncertain: NOTES-USED, a number of occurrences, must not follow ITEM-CODE, which has an OCCURS DEPENDING ON itself (HRLHLHPDF40F, general rule 3)
```

- **Without `ODOSLIDE`,** the default, the item does not move. The program runs, and `check` ends as without the message.
- **With `ODOSLIDE`,** also by `ODOOSVS`, the item moves with the number of elements before it. The program is refused before it runs, with the same text, also if no statement uses the table. Before, such a program could run, and `NOTES-USED` was shown as a space instead of `1`, as it was read from another place than its value.
- **A count item behind its own table** has another text, for example `NOTES-USED, the number of occurrences of NOTE-CODE, must not be between the start of NOTE-CODE and the end of its record (HRLHLHPDF40F, data-name-1 of OCCURS)`. The same holds for it.
- **Remedy:** move the count item before the first variable-length table of the record, or to a record of its own. The first changes the layout of the record, so change the files and programs which have it too.

## Values which came with a later version

**A program is affected if a version is set which is older than the value.** `dialect = "mf"` or `--dialect MF`, without a version, takes all values of this table.

| Value | Taken from | In an earlier version |
| --- | --- | --- |
| `SSRANGE"3"` | 3.0 (level 19), which brought it | refused |
| `SSRANGE"2"` | 3.0 (level 19) | refused, or accepted as `UDI073` |
| `COMP-6"3"` | 2.2 Update 2, and level 18 | refused, or accepted as `UDI074` |
| `FP-ROUNDING"COBOL370"` | 5.0 (level 20) | refused: up to 4.0 its name is `"COB370"` |
| `FP-ROUNDING"ISO2002"` | 2.2 Update 2 (level 18) | refused: leave the directive out, which has the same effect |
| `FP-ROUNDING"ENTCOBOL"`, `"MVS"`, `"OS390"` | level 12 | refused: write `"VSC2"`, which rounds the same |

This program is refused, as `SSRANGE"3"` came after 2.3 Update 2:

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-2.3-U2 PART.cbl
```

- **If your compiler takes the value,** the version is set too low. Set the one which you use, in `cobaltite.toml` or on the command line:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:VC-3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` and `--rules MF` name the storage rules, for which `run` asks at every version whose storage pages were not read, such as 3.0, 4.0 and 5.0. They are those of the dialect.

- **If the version is right, and the value is `"3"`,** your compiler does not have it. Leave the value out:

```
      $SET SSRANGE
```

  Only `SSRANGE"3"` lets a part have the length 0 when the program runs; with the others the program stops there. What else the values check: [SSRANGE](#ssrange). For Micro Focus a statement stops too which can change the argument of a function in its subscripts, if that is a part behind the end of its `LINKAGE` item: [what to write](move-subscripts.md#a-part-behind-the-end-of-its-item).
- **For `SSRANGE"2"` and `COMP-6"3"` in an earlier version** no page tells whether the compiler has the value. Cobaltite does with `SSRANGE"2"` what it does from 3.0 on, and takes `COMP-6"3"` as 2.2 Update 2 does: packed decimal without a sign. So leave the value or the directive out, or accept the point for one command or for the project:

```
cobaltite run --dialect MF:VC-2.3-U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  If the point is accepted, nothing promises that a Micro Focus compiler of that version takes the value.

**`FP-ROUNDING"COB370"` is taken from level 11 to 4.0 only.** From 5.0 on, and without a version, it is refused, as the page of the directive has `"COBOL370"` instead (HRCDRHCDIR8R). This program is refused:

```cobol
      $SET FP-ROUNDING"COB370"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROUND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           COMPUTE N = +7.6E0
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF ROUND.cbl
```

- **With 5.0 or later,** write `FP-ROUNDING"COBOL370"`. The program then shows `008`.
- **With 2.1 to 4.0,** keep the name and set the version, as `--dialect MF:VC-4.0 --rules MF`. The result is the same.

## SSRANGE

**For Micro Focus, `L(1:N)` can go beyond an item `L` of the LINKAGE SECTION, up to the end of the level 01 of the argument.** Old result: the run ends at the end of the item. New result: the program goes on with the bytes behind it. Affected are called programs which describe a parameter with fewer bytes than the caller passes, as the examples of the manual do (HRLHLHEXAM04):

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "SHOW" USING CUSTOMER N
           STOP RUN.
       END PROGRAM PARTS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 FIRST-BYTE PIC X.
       01 N PIC 9(4) COMP-5.
       PROCEDURE DIVISION USING FIRST-BYTE N.
           DISPLAY FIRST-BYTE(1:N)
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
cobaltite run --dialect MF PARTS.cbl
```

```
ATANAKA
```

- **For the old result,** give `SSRANGE"2"` or `"3"` (HRCDRHCDIR6Q):

```
      $SET SSRANGE"2"
```

```
FIRST-BYTE(1:7) is not within its 1 characters
```

- **Behind the level 01 of the argument the run ends** before anything is read or written. With 8 in `N`:

```
FIRST-BYTE goes up to byte 8, but the program was called with something of 7 bytes
```

- **`SSRANGE` without a value** checks the end from 3.0 on, as `"2"`. Before, it is as `"1"`, which checks only that start and length are positive.
- **Literals** such as `FIRST-BYTE(1:7)` are a warning (`DAT014`; old result: an error), and an error only with `SSRANGE"2"` or `"3"`.
- **Items of other sections, and the parameters of a section** (`P SECTION (REFERENCE H AS TD)`), end the run at the end of the item; so do other dialects.
- **The item of `RETURNING` in the header** is the item after `RETURNING` of the `CALL` (HRLHLHDPF602), so a part of it goes on in the record of that. Old result: the run ends with `RESULT(1:7) is not within its 1 characters`. New result, with `run`, compiled and in Java: the program fills the record. `SSRANGE"2"` gives the old result here too.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "FILLS" USING N RETURNING CODE-1
           DISPLAY CUSTOMER
           STOP RUN.
       END PROGRAM GETS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4) COMP-5.
       01 RESULT PIC X.
       PROCEDURE DIVISION USING N RETURNING RESULT.
           MOVE "BSUZUKI" TO RESULT(1:N)
           EXIT PROGRAM.
       END PROGRAM FILLS.
```

```
cobaltite run --dialect MF GETS.cbl
```

```
BSUZUKI
```

- **`CALL … USING BY CONTENT L(1:N)`** copies at most the bytes of the item where `N` is an item: a part which goes beyond it ends the run. With literals the copy is as long as the part.
- **`cobaltite java`:** translate the called program together with its callers. Alone, it gets a copy as long as the item, and the part stops there: not yet. Where such a part is an argument and less is behind it than the parameter has, the run ends at the `CALL`.
- **`cobaltite analyze`** marks such a statement, the statement which gives the storage away, as the `CALL`, and the other items of that storage with `linkage-memory` in `unknown`. `check` and `lint` add to their [remarks on these items](unused-values.md#words-in-a-remark-storage-which-is-passed-to-a-program) how they can be reached.

## COBDIR with several folders

**A command is refused if `COBDIR` is a list of folders, one of them has a file of directives, and that file would count.** The folders are apart by `:` or `;`. The files are `etc/cobol.dir`, on UNIX `etc/cobopt`, and what `USE` and `DIRECTIVES` name. The pages of Micro Focus speak of one folder for them, so Cobaltite cannot tell whether your compiler reads the file. A file which gives no directive does not count: an empty one, one of comments, or a `cobopt` with only lines such as `set COBPATH=…` or `cobextn: …`. If no folder of the list has a file which counts, nothing changes.

With a file `/opt/app/etc/cobol.dir`, this program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
export COBDIR=/opt/cobol:/opt/app
cobaltite run --dialect MF HELLO.cbl
```

```
not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/cobol.dir, but no page tells whether cobol.dir is looked for in each of them
```

- **`cobol.dir`, if your compiler reads it:** copy it to the current folder, with `--project` to the folder of the project. It is looked for there first, and `COBDIR` can stay as it is:

```
cp /opt/app/etc/cobol.dir .
```

- **`cobol.dir`, if your compiler does not read it:** give `NOCOBOLDIR`, on the command line or as `directives = ["NOCOBOLDIR"]` under `[source]` in `cobaltite.toml`:

```
cobaltite run --dialect MF --directives NOCOBOLDIR HELLO.cbl
```

- **`cobopt`:** set `COBDIR`, for Cobaltite, to the one folder whose `etc/cobopt` your compiler reads. The other folders are then not looked in: if your compiler reads the `cobol.dir` or the `cobsql.dir` of one of them, copy it to the current folder first, as above:

```
export COBDIR=/opt/app
```

- **A file which `USE` or `DIRECTIVES` names:** put it in the current folder, or give its whole path.

<a id="cobol-dir-and-cobopt-by-version"></a>
## cobol.dir and cobopt by version

**In which folder of `COBDIR` a `cobol.dir` counts depends on the version, so set the version which you compile with.** The current folder always comes first.

| Version | `cobol.dir` | `cobopt` (UNIX) |
| --- | --- | --- |
| COBOL 3.2 | `$COBDIR` | `$COBDIR` |
| Server Express 4.0 SP2 to 5.1; 2.1, 2.2, 2.2 Update 1, 2.3 | `$COBDIR` | `$COBDIR/etc` |
| 2.2 Update 2, 2.3 Update 1 and later | `$COBDIR/etc` | `$COBDIR/etc` |
| Other versions before 2.1 | no page found: a file in either place is refused | the same up to Server Express 4.0 SP1 |

Without a version, that of the latest counts, and a file in the other place is refused. So is a `cobol.dir` in `$COBDIR/etc` with `MF:VC-2.3`, as the versions before and after 2.3 look there. With a file `/opt/microfocus/cobol.dir`, this is refused:

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **Set the version**, here Server Express 5.0. In `cobaltite.toml` it is `dialect = "MF:SX-5.0"` with `rules = ["MF"]` under `[source]`:

```
cobaltite run --dialect MF:SX-5.0 --rules MF HELLO.cbl
```

- **For `MF:VC-2.3`, and for a version whose page was not found,** put the `cobol.dir` which your compiler reads in the current folder, with `--project` in the folder of the project. Give `NOCOBOLDIR` only if it reads none: neither file is then read.
- **For a `cobopt` with a version whose page was not found,** first put the `cobol.dir` and the `cobsql.dir` which your compiler reads in the current folder, as they are no longer looked for in the old `COBDIR`. Then set `COBOPT` to the path of the `cobopt` which it reads, if it reads one, and `COBDIR` to a folder without these files. If `COBOPT` has options already, write them at the end of a copy of that file, and name the copy. Here `unix.toml` is [the rule file for UNIX](#pic-n-and-pic-g-without-dbcs):

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX-2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` has either options, as `-C TRUNC`, or the path of a file with such options, seen from the current folder, as `COBOPT=temp/options`. If there is no such file, Cobaltite says so and runs nothing.

**A line `set COBCPY=…` in `cobopt` or `COBOPT` gives the folders of COBCPY on UNIX**, in place of `--cobcpy` and of `cobcpy` in `cobaltite.toml`, as `cob` sets the variable for the compiler. A warning tells it where the folders differ. The last such line counts:

```
set COBCPY=/u/app/copy:/u/shared/copy
```

- Write the folders themselves, and one variable a line: a line with `$HOME`, quotes, a space or a second variable is refused, as no page tells what `cob` makes of it. It stops a `COPY` only where no folder before those of COBCPY has the copybook, and not with `COPYPATH` or `COPYSEARCH"RM"`, nor where a later line sets COBCPY.
  - With a version before 2.1, and with `COPYSEARCH"RM-EXPANDED"`, only the first folder settles it: that of the program, or the current one with `COPYSEARCH"RM-EXPANDED"`. A copybook of `-I` or of `paths` is then refused too, as no page tells whether these come before COBCPY.
  - Cobaltite does not see what the folders of such a line have. If a folder before them has `CUSTREC.cpy` and one of them `CUSTREC.cbl`, it takes the first without a message, where it refuses the two if it knows the folders. Write the folders themselves to have this checked.
- Where you set `COBOPT` in a shell, use double quotes, as in `export COBOPT="set COBCPY=$HOME/copy"`: the shell then puts in the value of `$HOME`. In single quotes the `$` stays, and the line is refused.
- A line which sets `COBDIR` or `COBOPT` is refused, unless the environment has the same value. Take the line out, and set the variable in the environment. A value with `$`, quotes or a space is refused in any case.
- A variable set there also counts where `USE"$name"` or `directives.mf` names it. Others, such as `COBPATH` and `LANG`, change nothing in Cobaltite.

<a id="directives-mf"></a>
## directives.mf

**Cobaltite reads `directives.mf` as Visual COBOL and Enterprise Developer do from 9.0 on.** Its directives count after those of `cobol.dir` and before those of `cobopt` and `--directives`. Versions before 9.0 do not read it; `MF` without a version does. This one gives `TRUNC` to all sources with the extension `.cbl`:

```
@root
[*.cbl]
trunc
```

- **Folders:** the current folder, with `--project` that of the project, and those above it up to the file marked `@root`. The folder of the source does not count. The directives of the uppermost file come first, so those nearest to the current folder win.
- **Patterns:** as in `.editorconfig`, with an extension, and in the case of the file name. `[*.cbl]` matches in every folder below, `[sql/*.cbl]` only in `sql` beside the file. Each directive is on a line of its own.
- **Variables:** `${root.dir}`, `${directives.dir}`, `${source.path}`, `${source.dir}`, `${source.basename}`, `${source.name}`, `${source.ext}`, `${env.NAME}`, `${os.ds}` and `${os.ps}`. The folders end with a separator, as in `copypath(${root.dir}cpy)`. The last two need the platform ([set the platform](copybooks.md#set-the-platform)).
- **Several sources in one command** need the same directives. Give the others separately or in a project, where each source has its own.

**Configurations** (from 11.0 on, and with `MF` without a version) are files `directives.NAME.mf` in the folder of the last `directives.mf`. They count after it if `MFCROW_CONFIG` names them, as `debug` or `debug,64`; of several, the first name wins. Write them with a comma and no space. With a file `directives.debug.mf`:

```
[*.cbl]
constant DEBUG (1)
```

```
export MFCROW_CONFIG=debug
cobaltite run --dialect MF HELLO.cbl
```

**Where the pages do not tell what the compiler does, the command is refused, but only if it matters for your source.** The message names the file and the line, and what to write instead:

| In the file | Write |
| --- | --- |
| no `@root` in any file on the way up | `@root` as the first line of the uppermost one |
| `@root` after a pattern | `@root` as the first line |
| another word with `@`, as `@other` or `@ROOT` | take it out, or write `@root` |
| a directive before the first pattern | a pattern above it, as `[*.cbl]` |
| two directives on one line | each on its own line |
| a pattern without an extension, with `\`, a range of numbers such as `{1..3}`, or one name in braces | the names themselves, `/` between folders |
| `[a-c]`, where the source has a `b` or a `-` there: `.editorconfig` takes these three characters, a shell a range | each character, as `[abc]` |
| a comment after a directive with 9.0 | the comment on its own line |
| a source which is not below the folder of the file | start Cobaltite in the folder of the source or above it |
| a configuration in a folder above the last `directives.mf`, or with 9.0 or 10.0 | the file beside the last `directives.mf`; the version |
| `${env.NAME}` which is not set | set the variable |

- **If the file is not yours to change,** give its directives which are for your sources with `--directives` or as `directives` in `cobaltite.toml`, and turn the file off with `MFCROW_DISABLE`:

```
export MFCROW_DISABLE=Y
cobaltite run --dialect MF --directives TRUNC HELLO.cbl
```

## PIC N and PIC G without DBCS

**A program is affected if it uses `PIC N`, `PIC G` or a DBCS literal (`N"…"`, `G"…"`) and gives neither `DBCS` nor `NODBCS`. Write `DBCS"3"`: the question then does not come up.** The pages of Micro Focus contradict each other: that of `DBCS` gives `NODBCS` as the default, and `DIALECT"MF"`, the default dialect, sets `DBCS"3"`. At levels 8 to 10, and at level 11 on Windows, the default of `MF` does so. At level 11 on UNIX the pages agree on `NODBCS`. So on Windows too a program with one of these items needs the directive with 2.1 to 4.0 and with every version up to level 11. `DBCS"3"` in the program works at every version.

| Version | For UNIX | For Windows |
| --- | --- | --- |
| up to level 7 | refused, and not to be accepted | refused, and not to be accepted |
| levels 8 to 10 (COBOL 3.2, Object COBOL 4.1) | refused, or accepted as `UDI007` | refused, or accepted as `UDI007` |
| level 11 (Server Express 2.0 and 2.2, Net Express 3.0 and 3.1) | `NODBCS`: refused, and not to be accepted | refused, or accepted as `UDI007` |
| levels 12 to 15 | refused, or accepted as `UDI007` | `DBCS"3"` |
| 2.1 to 4.0 (levels 16 to 19) | refused, or accepted as `UDI007` | refused, or accepted as `UDI007` |
| from 5.0 on, and `MF` without a version | refused, or accepted as `UDI007` | `DBCS"3"` |

This program is refused with `unix.toml`, the [rule file for UNIX](copybooks.md#set-the-platform):

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUST-NAME PIC N(4) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl
```

- **Remedy:** write the directive before the program:

```
      $SET DBCS"3"
```

  or for the whole project, in `cobaltite.toml`:

```toml
[source]
dialect = "mf"
encoding = "Shift_JIS"
rules = ["unix.toml"]
directives = ['DBCS"3"']
```

- **`NODBCS` settles the question too,** but it is not for a program which has these items: Cobaltite then refuses them with `NODBCS is in effect`, as no page tells what they are without `DBCS`.
- **`DBCS` in your build:** if the compiler gets it from a file of directives or from the command line, give Cobaltite the same.
- **The encoding is needed as well:** `Shift_JIS` or `EUC-JP`, as the DBCS space and the bytes of the literals come from it.
- **To leave the program as it is,** accept the point. The program then runs with `DBCS"3"` and a warning, and nothing promises that your compiler does the same:

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified UDI007=unguaranteed NAMES.cbl
```

## Dialects of the mainframe

**With `DIALECT"ENTCOBOL"`, `"OS390"`, `"COBOL370"` to `"COBOL372"`, `"VSC23"` and `"VSC24"`, write `NOINDD NOOUTDD` after `DIALECT` if `DISPLAY` and `ACCEPT` are to use the terminal.** These dialects set `INDD` and `OUTDD`, with which the two statements use files. Cobaltite reads the file of `ACCEPT` and writes lines of text for `DISPLAY`, but the records of 121 bytes which these dialects set for it from 2.2 Update 2 on are refused, as no manual lays them out. This program is refused:

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(5) VALUE -120.
       PROCEDURE DIVISION.
           DISPLAY "AMOUNT " AMOUNT
           STOP RUN.
```

```
cobaltite run --dialect MF BALANCE.cbl
```

- **Remedy:** the directives in this order, as `DIALECT` sets both again when it comes later:

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD
```

```
AMOUNT 0012}
```

- **`DISPLAY` to a file:** for lines of text write `OUTDD"list.txt 132 L"` after `DIALECT`. Each `DISPLAY` without `UPON`, or `UPON SYSOUT`, then writes a line behind what the file has, and a text of more than 132 characters goes on in the next line. Lines of text need the [platform](copybooks.md#set-the-platform) of the program. From 2.1 to 2.2 Update 1 the dialects set such lines themselves, in the file `SYSOUT`. For records of 121 bytes in EBCDIC take `--unspecified UDI030=unguaranteed`: each has up to 120 characters of the text and spaces after it.
- **A last `DISPLAY … WITH NO ADVANCING`** to the file, which no other one follows, stops the run at its end (`UDI079`). End the line with one more `DISPLAY`, or take `--unspecified UDI079=unguaranteed`, with which the text is a last line. The message has the text which is not in the file, also when the run stops for another reason.
- **With Object COBOL 4.1** (`MF:OC-4.1`) a text or a line of input which is longer than the record of `OUTDD` or `INDD` loses the rest. From Net Express 3.0 and Server Express 2.0 on `DISPLAY` goes on in the next line, and `ACCEPT` stops the run: give the directive the length of the longest line, as in `INDD"cards.txt 200 L"`. COBOL 3.2 and the levels before it have neither directive, and refuse them: leave them out there.
- **`EXIT PROGRAM` with `RM`** is refused in a program which uses these files, as no manual tells whether it closes them. In a called program write `GOBACK`, which closes none, or `NOINDD NOOUTDD`.
- **`ACCEPT` from a file:** without `NOINDD` an `ACCEPT` without `FROM`, or `FROM SYSIN`, reads the next record of the file `SYSIN`, as on the mainframe. With these dialects a record has 80 bytes in EBCDIC, with nothing between two of them; from 2.1 to 2.2 Update 1 it is a line of text of up to 80 characters. The file is found as other external files, for example by the environment variable `dd_SYSIN`. For another file or for lines of text, write `INDD"cards.txt 80 L"` after `DIALECT`, from 2.1 to 2.2 Update 1 `INDD"cards.txt"`. Lines of text need the platform here too. An `ACCEPT` at the end of the file stops the run (`UDI078`): end the input with a record which the program knows, or take `--unspecified UDI078=unguaranteed`, with which the item keeps its value.
- **No change is needed** if the program has only `DISPLAY … UPON CONSOLE` and `ACCEPT … FROM CONSOLE`, `DATE` and the like: these do not use the files.
- **The sign in the last digit** is how `DISPLAY` shows a negative number with these dialects from 4.0 on: `}` is 0 with a minus, `J` to `R` are 1 to 9. For a sign in front, add `DISPSIGN"SEP"`:

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD DISPSIGN"SEP"
```

```
AMOUNT -00120
```

- **From 11.0 on `DISPSIGN"ROCKET"`** shows the sign as without a dialect of the mainframe, [by the description of the item](numbers.md#display-signs): `00120-` for `PIC S9(5)`, `-00120` with `SIGN LEADING` or `COMP-3`.
- **`DISPSIGN` itself is refused** in three cases. Before 4.0 the directive does not exist: remove it. `DISPLAY` then shows the sign separately; only at 3.0 a number of `USAGE DISPLAY` is shown [as it is stored](numbers.md#release-30-with-a-dialect-of-the-mainframe); `COMP-3` with a sign is refused in all of these ([`UDT078`](numbers.md#comp-3-with-directives-of-the-mainframe)). From 4.0 on it needs a value: write `"COMPAT"` or `"SEP"`. `"ROCKET"` is refused before 11.0.
- **The data is EBCDIC,** also in the files which the program writes. For ASCII data write `CHARSET"ASCII"` after `DIALECT`. `DISPLAY` of a signed number, also of `COMP`, `COMP-3` and `COMP-5`, then needs `SIGN"EBCDIC"`, `DISPSIGN"SEP"` or, from 11.0 on, `DISPSIGN"ROCKET"` too, or it is refused (`UDI076`). Before 4.0 it needs none of them; `COMP-3` with a sign is [refused there](numbers.md#comp-3-with-directives-of-the-mainframe).
- **With 2.1 to 2.2 Update 1** `COBOL370` to `COBOL372`, `VSC23` and `VSC24` set `STICKY-LINKAGE` without the value which it needs. A program with parameters is refused until `STICKY-LINKAGE"1"` or `"2"` comes after `DIALECT`. The two differ in a parameter which the caller leaves out.
- **`cobaltite java`** has not all that these dialects set. It translates such a program with `CHARSET"ASCII" NOMAPNAME TRUNC` after `DIALECT`, which changes what the program does: ASCII data, and `COMP` cut to its picture. A program with `DECLARATIVES`, `ENTRY` or parameterized sections needs `PERFORM-TYPE"MF"` too: the end of `PERFORM` is then as with `DIALECT"MF"`. With `"ENTCOBOL"` and `"OS390"` write `ARITHMETIC"VSC2"` too: numbers and intermediate results then have the limits of 18 digits, not 31. From 4.0 on `DISPLAY` of a number with a sign needs `DISPSIGN"SEP"` too or, from 11.0 on, `DISPSIGN"ROCKET"`, unless the sign is `SEPARATE`, as `SIGN"EBCDIC"` is not translated; or move it to an item such as `PIC -(5)9` and display that. A line of `$SET` ends at column 72 in fixed format, so use two:

```
      $SET DIALECT"ENTCOBOL" CHARSET"ASCII" NOMAPNAME
      $SET TRUNC ARITHMETIC"VSC2" NOINDD NOOUTDD
```

- **Not run yet:** `OSVS`, `DOSVS`, `VSC21`, `VSC22` and `MVS`, and all of these dialects before 2.1. See [differences between the versions](../dialects/dialect-versions.md).

## COMP-1 groups with DIALECT"ACU"

**A program is affected if it has `DIALECT"ACU"` or `COMP1"BINARY"`, and a group with `COMP-1` whose items have a `PICTURE`. It is not refused: each of these items has two bytes and a sign, whatever its picture.** An item with a `USAGE` of its own keeps that. `DIALECT"ACU"` sets `COMP1"BINARY"`. `DIALECT"RM"` does so too, but a program with it is not run yet, only analysed. This program shows the length of its record, 4. Without the directive it is 8, as each item is then a floating-point number of four bytes:

```cobol
      $SET DIALECT"ACU" DISPLAY"CONSOLE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS COMP-1.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY LENGTH OF TOTALS
           STOP RUN.
```

```
cobaltite run --dialect MF COUNTS.cbl
```

```
000000004
```

- **What to check:** the length of the record, if it is written to a file or passed to another program. An item holds numbers from -9999 to 9999 as `S9(4) COMP` does, so the eight digits of the picture do not fit.
- **If the pictures are to count,** take `COMP-1` away from the group, and give it to the items which need it. The record then has 10 bytes:

```cobol
       01 TOTALS.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) COMP-1 VALUE 7.
```

## Operators of level 78 with LEVEL78-PREC

**A program is affected if it has `LEVEL78-PREC` (from 11.0 on) and a level 78 whose value has `AND`, `OR`, `EXCLUSIVE OR` or `NOT` beside another operator, such as `+`.** The directive gives arithmetic its usual order: `**`, then `*` and `/`, then `+` and `-`, then `B-AND`, `B-XOR` and `B-OR`. So `6 + 5 * 12` is 66, not 132. No page tells where the four others belong. This program is refused:

```cobol
      $SET LEVEL78-PREC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 PAGE-LINES VALUE 6 + 5 * 12.
       78 FLAG-MASK  VALUE 6 AND 3 + 1.
       PROCEDURE DIVISION.
           DISPLAY PAGE-LINES ' ' FLAG-MASK
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-11.0 MASKS.cbl
```

```
not supported: FLAG-MASK, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC, and no page tells which of them comes first (chq1747658133654): put parentheses around the part which comes first, and around NOT with the operator before it, as in (a AND NOT b) AND c
```

- **Remedy:** put parentheses around the part which is to come first. The program then shows:

```cobol
       78 FLAG-MASK  VALUE (6 AND 3) + 1.
```

```
66 3
```

- **`NOT` with an operator after its operand** is refused too, as in `6 AND NOT 3 AND 5`: `NOT` can be that of `3` or of `3 AND 5`. Write `(6 AND NOT 3) AND 5`.
- **Without the directive,** the default, all operators go from left to right, and the program is taken: `PAGE-LINES` is then 132. To set that for the constants after a line, write

```
      $SET NOLEVEL78-PREC
```

## Subscripts outside a table with NOBOUND

**Which subscripts end the run is told in [a subscript outside its table](table-bounds.md), with who is affected and what to do.** `NOBOUND` is also set by `NOCHECK` and by the dialects of the mainframe, such as `DIALECT"ENTCOBOL"`; to have the check again, write `BOUND` after `DIALECT`.

## Directives in the middle of a program

**A directive which its page allows anywhere counts from its `$SET` on, also within a program:** `RESTRICT-GOTO` for the statements after it, `IDXFORMAT` for the `SELECT` clauses after it, `RDW` for the `FD` entries after it ([list](../dialects/compatibility/option-effects.md)). Two cases are refused as no page settles them: an indexed file whose `SELECT` and `OPEN` have different formats, or one with `KEYCHECK` and the other with `NOKEYCHECK`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ORDERS ASSIGN "orders.dat"
               ORGANIZATION INDEXED RECORD KEY ORDER-NO.
      $SET IDXFORMAT"3"
       DATA DIVISION.
       FILE SECTION.
       FD ORDERS.
       01 ORDER-REC.
          05 ORDER-NO PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT ORDERS
           CLOSE ORDERS
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
not supported: opening ORDERS, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3", as no page tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT
```

- **Remedy:** move the directive before the `SELECT` if it is for that file. Cobaltite has only the formats `"0"` and `"8"`, so the `OPEN` is refused with another one there too. If it is for other files, set `IDXFORMAT"0"` again after their `SELECT`s:

```
      $SET IDXFORMAT"0"
```

- **Who is affected by `KEYCHECK`:** a program with `$SET NOKEYCHECK` or `KEYCHECK` between the `SELECT` of an indexed file and its `OPEN`. It stops at the `OPEN`; move the directive before the `SELECT`.
- **Not yet within a program:** `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64`; `SWITCH-TYPE` between two statements which use a switch. A directive there which changes nothing is accepted, as `$SET CASE` where `CASE` is the default (UNIX from level 16, [program names](program-names.md#the-default-on-unix)); `$SET NOCASE` there changes the default and is refused: set `NOCASE` before the program or outside it, in `cobol.dir`, `cobaltite.toml` or `--directives`.

**`REMAINDER` and `SWITCH-TYPE` count from their `$SET` on, as the others** (HRCDRHCDIR96, HRCDRHCDIR6V): each `DIVIDE` goes by the last `REMAINDER` before it in the source. A program with one of them behind its first statement was refused; it runs now. It is still refused where statements before and behind a `SWITCH-TYPE` with another value use a switch: write the `$SET` before the first of them or behind the last.

**Each `READ` goes by the last `RETRYLOCK` or `NORETRYLOCK` before it** (HRCDRHCDIR5P), also a `READ` in a contained program of a `GLOBAL` file which the program around it describes. A program with one setting for the whole source is not affected. Who is, for a record which another file has locked:

| Program | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Two `READ` statements of one file, with `RETRYLOCK` between them; an `EXTERNAL` file whose programs differ in `RETRYLOCK`, with a second file open on its path | Refused, before the run or at the `CALL` | Runs, each `READ` by its own setting | Nothing |
| A contained program reads a `GLOBAL` file; `RETRYLOCK` stands before the contained program and not before the outer one | The `READ` had 9/068 | It waits; if a file of the same run has the lock, the run stops | `$SET NORETRYLOCK` before the contained program |
| The reverse: `RETRYLOCK` at the top, `NORETRYLOCK` before the contained program | The `READ` waited, or the run stopped | 9/068 | `$SET RETRYLOCK` before the contained program |

This `READ` of `SHOWS` waits for a record which the run itself has locked, so the run stops:

```cobol
      $SET RETRYLOCK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CHANGES ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S1.
           SELECT LISTING ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S2.
       DATA DIVISION.
       FILE SECTION.
       FD CHANGES.
       01 CHANGED PIC X(3).
       FD LISTING GLOBAL.
       01 LISTED PIC X(3).
       WORKING-STORAGE SECTION.
       01 S1 PIC XX.
       01 S2 PIC XX GLOBAL.
       PROCEDURE DIVISION.
           OPEN OUTPUT CHANGES
           MOVE "nut" TO CHANGED
           WRITE CHANGED
           CLOSE CHANGES
           OPEN I-O CHANGES LISTING
           READ CHANGES
           CALL "SHOWS"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       PROCEDURE DIVISION.
           READ LISTING
           IF S2 = X"3944" DISPLAY "in use" END-IF
           EXIT PROGRAM.
       END PROGRAM SHOWS.
       END PROGRAM STOCK.
```

```
cobaltite run --dialect MF STOCK.cbl
```

```
READ of a record of the file LISTING: another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068
```

Write `$SET NORETRYLOCK` before the `IDENTIFICATION DIVISION` of `SHOWS`: the program then shows `in use`.

**A directive which has to stand first is refused behind the first line of code, also where it changes nothing** (HRCDRHCDIR0X, HHBUCHCOMP08). These ran there without a word, and stop the program now:

- `NOACU`, `ACUUNDERSCORE`, `NOACUUNDERSCORE`, `NOCHECKREFMOD`, `COLLECTION`, `COLLECTION"…"`, `NOCOLLECTION`, `NOCOMMAND-LINE-LINKAGE`, `NOCOMS85`, `COPYSEARCH"MF"`, `COPYSEARCH"RM"`, `COPYSEARCH"RM-EXPANDED"`, `NODISPLAYAT`, `DPC-IN-DATA"XML"`, `EBC-COL-SEQ"1"`, `FASTINIT`, `GNTLITLINKSTD`, `NOGNTLITLINKSTD`, `NOHOSTRW`, `NOILCLR`, `NOILCUTPREFIX`, `NOILOPTIMIZEDATA`, `NOILSMARTLINKAGE`, `NOILSMARTRESTRICT`, `NOILSMARTSERIAL`, `NOINIT-BY-TYPE`, `INITPTR`, `JAVA-CALLABLE`, `NOJAVA-CALLABLE`, `NOJVMDECIMAL`, `NOMAINFRAME-FLOATING-POINT`, `NOMANAGED-FNC-PARAM-BY`, `METHODDEFAULT"REFERENCE"`, `NLS-CURRENCY-LENGTH"…"`, `NONUMPROC`, `NORMFILEERRORS`, `RTNCODE-TYPE"COMP"`, `NOSIGNDISCARD`, `SORTTYPE"DFSORT"`, `XMLPARSE"XMLSS"`
- From 11.0 on `NOJVMCLASSPATH`, `NOJVMTARGET`, `NOILSTRINGLOAD`, and from 12.0 on `NOSYNC`. `NOJVMTARGET` and `NOILSTRINGLOAD` before 11.0, and `NOSYNC` before 12.0, are taken as before: no page here says that they stand first.
- Up to 4.0 `NOCALLMCS` and `COMS85`
- Up to 2.3 Update 2 `NOFASTINIT`, `NOHOSTSIGNS` and `NOTRUNCALLNAME`
- Up to 2.2 Update 2 `COMP5-BYTE-ORDER"NATIVE"`

Before 2.3 `NLS-CURRENCY-LENGTH"…"` is taken there as before, as these versions have no page of it.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET NOCOMS85
           STOP RUN.
```

```
cobaltite run --dialect MF TOTALS.cbl
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

What to do: put the line before `IDENTIFICATION DIVISION`, or take it out. Other forms of these directives were refused there before. `NOJVMCLASSPATH` from 2.1 to 10.0 may not stand in `$SET` at all, as the directives of the next paragraph, and is taken with `PRT003`.

**A directive which its page does not allow in `$SET` is taken, and `check` and `lint` tell it** (`PRT003`): `COBIDY`, `CONFIRM`, `COPYLBR`, `DATE`, `ECHOALL`, `ERRLIST`, `FCD3`, `FLAGSINEDIT`, `IDYSRCPATH`, `NOILINCREMENTALBUILD`, `INT`, `NOLNKALIGN`, `PREPLIST`, `PROFILE`, `REFNO`, `TIME`, `VERBOSE`, `NOWB`, `NOWB2`, `NOWB3`, `NODOTNET`, `NOILGEN`, `NOJVMGEN`. So are `NOJVMCLASSPATH` up to 10.0 (from 11.0 on `JVMCLASSPATH` has to stand before the first line of code), and the forms `LIST"filename"`, `LIST()`, `PRINT"filename"` and `PRINT()`; `LIST`, `NOLIST`, `PRINT` and `NOPRINT` without a destination may stand anywhere. `check` prints a remark and ends with 0; `lint` prints a warning and ends with 1. None changes what the program does here: take the line out, give the directive with `--directives`, or [turn the rule off](lint.md).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMED.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint --dialect MF TIMED.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**`PROGID-INT-NAME` behind the beginning of the program stops it; an earlier Cobaltite took it there without a word:** `not supported: the option PROGID-INT-NAME, which is not before the first program`. Put it before `IDENTIFICATION DIVISION`, or take it out: it changes [the name by which a `CALL` finds the file](program-names.md#a-program-called-by-the-name-of-its-file). `INT`, `GNT` and `OBJ` with a name change that too, but only before `IDENTIFICATION DIVISION` or with `--directives`; behind it the program runs and the file keeps its name. `INT` in the source is told with `PRT003`, `GNT` and `OBJ` are not.

**Server Express (`MF:SX-2.0` to `MF:SX-5.0`, and `MF:LEVEL-11`, which stands for 2.2): `REMAINDER` has to stand first** (cyadir), and is refused behind the first line of code. That holds for `REMAINDER"1"` too, which changes nothing and ran there: take it out, or put it before `IDENTIFICATION DIVISION`. What a `DIVIDE` gives does not change: `REMAINDER"1"` is the default.

## Names longer than IDENTIFIERLEN

**A word of COBOL which is longer than `IDENTIFIERLEN` runs under its first characters: names which differ only after them are the same name.** `"30"` and `"31"` count characters, but bytes in a source in UTF-8; `"62"`, which `ACU` sets, and `"128"`, the default, count bytes (GUID-E0DE015B). That holds for data, also as host variables of `EXEC SQL`, for paragraphs and files, and also for the words of `PROGRAM-ID`, `EXTERNAL` and `ASSIGN` and the tags of `XML GENERATE` and `JSON GENERATE`. The text of a literal is not cut (HRCDRHCDIR99). So the `CALL` of this program is refused:

```cobol
      $SET IDENTIFIERLEN"30"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-BALANCE-OF-LAST-MONTH-2024 PIC 9(3) VALUE 120.
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-BALANCE-OF-LAST-MONTH-2025
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT"
           STOP RUN.
       END PROGRAM BALANCES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT.
       PROCEDURE DIVISION.
           DISPLAY "PRINTED"
           GOBACK.
```

```
cobaltite run --dialect MF BALANCES.cbl
```

```
not supported: CALL of CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to CUSTOMER-BALANCE-OF-LAST-MONTH
```

- **Remedy:** write the name which the program has, with its first 30 characters. The program then shows:

```cobol
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH"
```

```
120
PRINTED
```

- **Each word which is cut has a warning,** from `run`, `check` and the other commands:

```
BALANCES.cbl: warning: 6:11: the word CUSTOMER-BALANCE-OF-LAST-MONTH-2024 is taken as CUSTOMER-BALANCE-OF-LAST-MONTH, as only 30 bytes of a name count with IDENTIFIERLEN"30"
```

- **What to check:** two names which are the same up to the limit. Two items of one group, or two paragraphs of one section, are then an error where the name is used (`… is ambiguous`); in two groups `OF` tells them apart. Two `EXTERNAL` records of one program must not become the same (HRLHLHPDF409).
- **The program can be in another file of the run:** the `CALL` is refused there too, also with `ON EXCEPTION`. `CANCEL` and `SET ... TO ENTRY` are refused as `CALL` is.
- **Methods:** the word of `METHOD-ID` is cut and the literal of `INVOKE` is not. `INVOKE` with the whole word stops the run with `does not understand`; write the first characters which count.
- **An item in `CALL` or `CANCEL`** is refused too if it is long enough for the whole word. Make it as long as the cut name, or write a literal.
- **Whole words** are compared in `COPY REPLACING` and `REPLACE`, which come before the cut.
- **To keep the names apart,** set a longer value, such as `IDENTIFIERLEN"128"`, or leave the directive out.

## Constants of CONSTANT in $IF

**`$IF` asks for a constant of `$SET CONSTANT` as for one of level 78, so `$IF RELEASE = 2` and `$IF RELEASE DEFINED` hold after `$SET CONSTANT RELEASE (2)`** (HRLHLHCOMP0N, HRCDRHCDIR24). This decides which lines are in the program:

```cobol
      $SET CONSTANT RELEASE (2)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       PROCEDURE DIVISION.
      $IF RELEASE = 2
           DISPLAY "release 2"
      $ELSE
           DISPLAY "another release"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF BUILD.cbl
```

```
release 2
```

- **What to check:** a source which has both, `$SET CONSTANT` and a `$IF` with the same name: the lines after `$IF` are in the program if the value is the same, those after `$ELSE` if not.

## The record after a WRITE with FDCLEAR

**A program is affected if it has `FDCLEAR` or `DIALECT"ENTCOBOL"`, and uses the record after a `WRITE` which failed. After an invalid key, or beyond the boundaries of a sequential file (status 34), the record is still there. Older versions of Cobaltite cleared it.** After any other `WRITE` the record area holds the byte of `DEFAULTBYTE`: a space by default, x"00" with `DIALECT"ENTCOBOL"`. The page of `WRITE` says that a `WRITE` which fails so leaves the record area unaffected (HRLHLHPDFC0E). This program is not refused:

```cobol
      $SET FDCLEAR
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY PART.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD.
          05 PART PIC X(3).
          05 ITEM PIC X(5).
       PROCEDURE DIVISION.
           OPEN OUTPUT STOCK
           MOVE "A01BOLTS" TO STOCK-RECORD
           PERFORM ADD-RECORD
           MOVE "A01SCREW" TO STOCK-RECORD
           PERFORM ADD-RECORD
           CLOSE STOCK
           STOP RUN.
       ADD-RECORD.
           WRITE STOCK-RECORD
               INVALID KEY DISPLAY "not added: [" STOCK-RECORD "]"
               NOT INVALID KEY DISPLAY "added: [" STOCK-RECORD "]"
           END-WRITE.
```

```
cobaltite run --dialect MF ADDS.cbl
```

```
added: [        ]
not added: [A01SCREW]
```

- **Who sees it:** the statements of `INVALID KEY`, a `USE` procedure for errors, and what follows the `WRITE` in a program with `FILE STATUS`. Older versions showed `not added: [        ]` here.
- **What to check:** a program which takes the record for empty after such a failure. Move spaces to it in `INVALID KEY`.
- **Other failures,** such as a `WRITE` to a file which is not open (status 48) or on a full disk (9/007), clear the record as before. This is our reading, as no page names them.

## READY TRACE, RESET TRACE and ENTER on a line of their own

**A program is affected if `READY TRACE.` or `RESET TRACE.` stands alone on a line with its full stop, and there is an `IF` or another statement before it which nothing has ended yet.** The full stop ends that statement, as any full stop does. This holds for the dialects `MF`, `IBM` and `GC`. Older versions of Cobaltite dropped the line with its full stop, and what follows still belonged to the `IF`. This program shows `DONE`; those versions showed nothing:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QUANTITY PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           IF QUANTITY = 1
               DISPLAY "ONE"
           READY TRACE.
           DISPLAY "DONE"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
DONE
```

- **If the statements after the line are to belong to the `IF`,** take the line out, and write `END-IF` where the `IF` is to end.
- **With the directive `TRACE`** of Micro Focus `READY TRACE` and `RESET TRACE` are refused, also alone on a line, as no page tells how the names of the paragraphs are shown. Older versions of Cobaltite ran a program with such a line without the trace. Without `TRACE`, or with `NOTRACE`, the default, the two do nothing.
- **`ENTER COBOL.`** is a comment with `MF` and `IBM`, and its full stop ends an `IF` in the same way. Older versions of Cobaltite refused such a line, so no program which ran changes. With `GC` it is refused, as before: GnuCOBOL does not have the statement. Take the line out.
- **Other dialects** read such a line as a directive, and its full stop ends nothing.

## SYNC with ACUSYNC

**A program is affected if it has `ACUSYNC`, or `DIALECT"ACU"`, which sets it, and an item with `SYNC`. It runs now; older versions of Cobaltite refused it.** Binary items stand on a multiple of 2, 4 or 8 bytes, by their own size. A group stands on the largest boundary of its items with `SYNC`, and is filled to a multiple of it (GUID-363C40C7). So this record of 9 bytes has 16:

```cobol
      $SET ACUSYNC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE-REC.
          05 RATE-VALUE PIC S9(18) COMP SYNC.
          05 RATE-KIND PIC X.
       01 N PIC 99.
       PROCEDURE DIVISION.
           MOVE LENGTH OF RATE-REC TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF RATES.cbl
```

```
16
```

- **What to check:** files and other programs which have the record without the filler. To keep the record of 9 bytes, take `SYNC` away: there is no directive `NOACUSYNC`.
- **Still refused:** an item with `SYNC` of more than 8 bytes, one of 8 bytes with `MFSYNC"4"`, one of 4 or 8 bytes with `MFSYNC"2"`, a group with `OCCURS DEPENDING ON` and an item with `SYNC`, and an item with `SYNC` which redefines one that does not stand on its boundary, such as `C REDEFINES B COMP-2 SYNC` where `B` is behind a `PIC X` (`UDI081`), as no page tells which boundary or length it has. Such a program stops even if it does not use the item. Write `MFSYNC"8"`, or take `SYNC` away and write the filler as an item. For a redefinition, take away its `SYNC`, or put filler before the item which it redefines.

## Binary literals and BINLIT

**`B"101"` is the number 5, unless `BINLIT"BOOLEAN"` is given or an item of `PIC 1` comes before it** (GUID-9B910ADC). Older versions of Cobaltite refused such a program.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE B"101" TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF BITS.cbl
```

```
005
```

- **Still refused:** the number where the count of its digits matters, such as `DISPLAY B"101"` or a `MOVE` to an item of `PIC X`, and a literal of more than 64 digits (`UDI083`), as no page tells how many digits it has. A literal as a subscript, such as `C(B"11")`, or before `TIMES` is not supported yet: write `C(3)` and `3 TIMES`.
- **If you want the characters `101`,** write the directive before the program. A `MOVE` to `PIC X(3)` then gives `101`:

```
      $SET BINLIT"BOOLEAN"
```

- **If you want the number,** move the literal to a numeric item first, and use that item.

## The order of characters with NATIVE"EBCDIC"

**`NATIVE"EBCDIC"` without `CHARSET"EBCDIC"` compares and sorts ASCII data in the order of EBCDIC: small letters, capitals, digits** (HRCDRHCDIR4I, HRLHLHACHA01). Older versions of Cobaltite refused every program with it. The data stay ASCII, and the keys of indexed files stay in the order of ASCII. This program sorts four names:

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           ALPHABET ASCII-ORDER IS STANDARD-1.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT W ASSIGN TO "W".
       DATA DIVISION.
       FILE SECTION.
       SD W.
       01 NAME PIC X(6).
       WORKING-STORAGE SECTION.
       01 DONE PIC X VALUE "N".
       PROCEDURE DIVISION.
           SORT W ON ASCENDING KEY NAME
               INPUT PROCEDURE FILL
               OUTPUT PROCEDURE SHOW
           STOP RUN.
       FILL.
           MOVE "4711-A" TO NAME RELEASE NAME
           MOVE "SUZUKI" TO NAME RELEASE NAME
           MOVE "suzuki" TO NAME RELEASE NAME
           MOVE "山田" TO NAME RELEASE NAME.
       SHOW.
           PERFORM UNTIL DONE = "Y"
               RETURN W AT END MOVE "Y" TO DONE
                   NOT AT END DISPLAY NAME
               END-RETURN
           END-PERFORM.
```

```
cobaltite run --dialect MF NAMES.cbl
```

**It stops at the `SORT`**, as no page gives a place in this order to a byte above `X"7F"`, such as those of kanji. The same holds for `[`, `]` and `^`, and `|` has three places. The program stops only where such a byte decides the order: in `<` and `>`, `THRU`, `SEARCH ALL`, `SORT` and `MERGE`, and in the functions `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, `ORD` and `CHAR`. `=` never stops.

There are two ways out, **which give different results**:

- **Accept the point.** The bytes without a place then go where code page 37 has them, but for `X"B0"`, `X"B1"` and `X"C9"`, whose places there belong to other characters. All others keep the order of EBCDIC. No page says that this is the order of Micro Focus, so there is a warning:

```
cobaltite run --dialect MF --unspecified UDI084=unguaranteed NAMES.cbl
```

```
山田
suzuki
SUZUKI
4711-A
```

- **Take the order of ASCII,** with `COLLATING SEQUENCE IS ASCII-ORDER` behind `KEY NAME`. This is not the order of the mainframe: digits come before capitals, and these before small letters:

```
4711-A
SUZUKI
suzuki
山田
```

  For a whole program write `OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.` before `SPECIAL-NAMES`.

**Of several ranges write the certain one first.** The ranges of a level 88 and the `WHEN`s of an `EVALUATE` are asked in the order in which they are written. This program stops, as `"2"` may be between `"["` and `"5"`:

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X VALUE "2".
          88 WANTED VALUE "[" THRU "5" "1" THRU "3".
       PROCEDURE DIVISION.
           IF WANTED DISPLAY "WANTED" ELSE DISPLAY "OTHER".
           STOP RUN.
```

```
cobaltite run --dialect MF RANGES.cbl
```

With `VALUE "1" THRU "3" "[" THRU "5"` it displays `WANTED`.

**Not supported yet with `NATIVE"EBCDIC"`,** and refused before the program runs, if a statement uses it:

| Refused | Write instead |
| --- | --- |
| `CLASS DIGITS IS "0" THRU "9"`, and a class with a number | All its characters: `CLASS DIGITS IS "0123456789"` |
| `COLLATING SEQUENCE` or `PROGRAM COLLATING SEQUENCE` with `ALPHABET HOST IS EBCDIC` or `ALPHABET HOST IS NATIVE` | Nothing: leave the phrase out, as this is the order without it |
| The same in a `SORT` or `MERGE` of a program which has another `PROGRAM COLLATING SEQUENCE` | The `SORT` in a separate program with `NATIVE"EBCDIC"` and without `PROGRAM COLLATING SEQUENCE`, which is called |
| The same with an alphabet of literals, such as `ALPHABET OWN IS "Z" "A"` | The program without `NATIVE"EBCDIC"`, if the characters which the alphabet does not name may follow in the order of ASCII |
| `SYMBOLIC CHARACTERS BIG-A IS 194` | The number in ASCII: `SYMBOLIC CHARACTERS BIG-A IS 66 IN ASCII-ORDER` |
| `CODE-SET IS HOST` with `ALPHABET HOST IS NATIVE` | Nothing: leave the clause out, as it translates nothing |

## The special register CURRENT-DATE

**`MOVE CURRENT-DATE` gives the date as `MM/DD/YY`, and after `CURRENT-DATE"DDMMYY"` as `DD/MM/YY`** (HRCDRHCDIR2C, HRLHLHCLANU020). Older versions of Cobaltite refused the register and the value `"DDMMYY"`. This program shows the day first:

```cobol
      $SET CURRENT-DATE"DDMMYY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TODAY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC X(8).
       PROCEDURE DIVISION.
           MOVE CURRENT-DATE TO D
           DISPLAY D
           STOP RUN.
```

```
cobaltite run --dialect MF TODAY.cbl
```

- **Still refused:** the register anywhere but as what a `MOVE` sends, as its page allows it only there. Move it to an item of `PIC X(8)`, and use that item.
- **Server Express 2.0 and 2.2** have the values `"MMDDYYYY"`, their default, and `"DDMMYYYY"`, and no page tells how a year of four digits stands in the 8 characters. So the `MOVE` is refused with these versions (`UDI082`), here without the `$SET`, as they do not have `"DDMMYY"`:

```
cobaltite run --dialect MF:SX-2.2 --rules MF TODAY.cbl
```

  Use `FUNCTION CURRENT-DATE` there: its first 8 characters are the year with four digits, the month and the day.
- **`CURRENT-DATE"MMDDYY"` with Server Express 2.0 and 2.2** was accepted by older versions of Cobaltite, without an effect. Now the program stops before it runs, also if it does not use the register, as these versions do not have the value: `its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2`. Remove the directive; a program without the register then runs as before.


## Conditions of $IF and >>IF

**A program is affected if a `$IF`, `>>IF` or `>>EVALUATE` of Micro Focus has a condition whose result the manuals tell, and Cobaltite took another branch or both, or if it has one which nobody can work out.** The first compiles the branch which the manual names. The second stops with a message before anything runs, and no branch of it is executed. This program is refused:

```cobol
      $SET CONSTANT SITE"PC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 MAX-LINES VALUE 60.
       PROCEDURE DIVISION.
      $IF SITE = "PC"
           DISPLAY "pc"
      $ELSE
           DISPLAY "unix"
      $END
      $IF MAX-LINES > 50
           DISPLAY "long"
      $END
      $IF IBMCOMP SET
           DISPLAY "ibmcomp"
      $END
      $IF TRACE-LEVEL = 1
           DISPLAY "trace"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF --directives IBMCOMP BUILD.cbl
```

```
not supported: TRACE-LEVEL is not defined, so it has no value to compare
```

- **Remedy:** define the constant, or ask `$IF TRACE-LEVEL DEFINED`. With this line before the first `$IF` the program shows:

```cobol
      $SET CONSTANT TRACE-LEVEL(0)
```

```
pc
long
ibmcomp
```

What counts now, and what is refused:

| Condition | Result | Page |
| --- | --- | --- |
| `$IF` with a constant of the directive `CONSTANT` or of level 78 | Its value is compared, numbers by value | HRLHLHCOMP0N, HRCDRHCDIR24 |
| `$IF … SET` | The directives in effect, from `$SET`, `--directives`, `cobol.dir`, the dialect and the defaults | HRLHLHCOMP0N |
| `>>DEFINE`, `>>IF`, `>>EVALUATE` with a calculation | It is worked out with integers | GUID-1B6133F8 |
| A quotient there which is no integer, as `5 / 2` | At levels 11 and 12 it is cut to an integer; otherwise refused: no page tells what it becomes (`USR014`), and no level of `--unspecified` accepts it. Write the integer that is meant | lhcomp06, GUID-1B6133F8 |
| `>>IF` with texts of different length | The shorter one is filled with spaces; in `>>EVALUATE` they are not equal | GUID-EA3F430A, GUID-6AF0F900 |
| A name which is not defined, compared | Refused; `DEFINED` can ask for it | HRLHLHCOMP0N, GUID-1A4F8633 |
| A symbol of `EXEC ORACLE DEFINE` or of the option `DEFINE` of Pro\*COBOL | Only `EXEC ORACLE IFDEF` and `IFNDEF` ask for it; for `$IF` and `>>IF` it is not defined | HRLHLHCOMP0N, GUID-1A4F8633 |
| `>>DEFINE … AS PARAMETER` for which no directive `DEFINE` gives a value | The name is not defined. If it had a value, it needs `OVERRIDE` | GUID-1A4F8633 |
| `$IF X DEFINED` after a level 78 in a copybook with `REPLACING` | Refused if nothing else defines `X`, as the replaced text could | HRLHLHCOMP0N |
| `>>DEFINE` of a name which has another value, without `OVERRIDE` | Refused | GUID-1A4F8633 |
| A number compared with a text, texts with `<` or `>`, `V = 1 OR 5` | Refused | GUID-EA3F430A |
| A block without its `$END`, `>>END-IF` or `>>END-EVALUATE`; one of `>>IF` or `>>EVALUATE` with a part in a copybook and a part in the source | Refused | HRLHLHCOMP0M, GUID-FA468BC8 |
| `$IF` in the source and its `$END` in a copybook, or the other way round | Taken, as the text copied stands in the place of `COPY`. A `COPY` in the text which is left out is not read, so its `$END` does not count and the block has no end: write the `$END` in the source | HRLHLHCOMP02, HRLHLHCOMP0M, HRLHLHCOMP0N |
| A second `$ELSE` | Refused: no page tells what happens (`USR011`), and no level of `--unspecified` accepts it | HRLHLHCOMP0L |
| A `$ELSE` or `$END` without its `$IF` | The line is ignored, with the warning `COBCH0650 No matching $IF - ignored` | ngz1742953186086 |
| A boolean value alone, as `>>IF V` after `>>DEFINE V AS B'1'`, or `>>WHEN V` after `>>EVALUATE TRUE`; also a `V` of `>>DEFINE V AS PARAMETER` to which `DEFINE V(TRUE)` gives the value | Refused without `BINLIT"BOOLEAN"`, at releases 11.0 and 12.0 and without a release. Write `$SET BINLIT"BOOLEAN"` before it | YG_KLQcp4_rj44fxtt1Gug, kof1742953057980, GUID-9B910ADC |
| A symbol of `EXEC ORACLE DEFINE`, or of the option `DEFINE`, which begins with a digit or has a hyphen | Refused. Give it another name | GUID-1252DB09 |
| `$DISPLAY` with a text | The text is told among the messages, not in the output of the program | HRLHLHCOMP0K |
| `__unix` or `__windows`, where nothing tells the platform and the result differs by it | Refused. Give `platform` in a rule file, or `--define` | HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw |
| The same, where the result is the same on both, as `__unix DEFINED OR __windows DEFINED` | It is taken | HRLHLHCOMP0N, GUID-55BBB7F9 |
| `__unix` or `__windows` which the source defines itself, by `>>DEFINE` for `>>IF`, by `CONSTANT` or level 78 for `$IF` | Defined | GUID-1A4F8633, HRLHLHCOMP0N |

**A program of Micro Focus is affected, too, if `$IF`, `$ELIF`, `>>IF`, `>>WHEN` or `>>DEFINE` asks for `__unix` or `__windows`, and nothing tells the platform.** From release 9.0 on, and without a release, the compiler defines one of the two by the platform which compiles. Cobaltite works the condition out for both. Where the results are the same, that branch is taken; where they differ, the program is refused before it runs:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACE.
       PROCEDURE DIVISION.
       >>IF __unix DEFINED
           DISPLAY "unix"
       >>ELSE
           DISPLAY "windows"
       >>END-IF
           STOP RUN.
```

```
cobaltite run --dialect MF PLACE.cbl
```

```
not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles
```

- **Remedy:** give the platform once for the project, in a rule file:

```toml
# on-unix.toml
format = 1
name = "on-unix"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --rules on-unix.toml PLACE.cbl
```

- Or give it for one command, `--define __unix` or `--define __windows`:

```
cobaltite run --dialect MF --define __unix PLACE.cbl
```

- `check` and `lint` tell the refusal as `uncertain` and read the source as on UNIX. The end of the message says so, and that the branch for Windows was not checked. If only the text for Windows can be parsed, it is the other way round. A class whose data the source gets by `WITH DATA` is read the same way; if it is not among the sources given, the message is at the class which gets the data.
- The [graph](../ai/graph-export/units.md) has both branches and the refusal as a warning.


## The size of pointers and RETURN-CODE

On 64-bit UNIX pointers and `RETURN-CODE` have 8 bytes, as `P64` is the default there; on Windows they have 4, as `NOP64` is ([evidence](../evidence/micro-focus.md#mf-p64-default)). So Cobaltite needs to know the platform where the size shows.

| Your rules say | Pointers and `RETURN-CODE` |
| --- | --- |
| `platform = "unix"` | 8 bytes, from level 16 on (Visual COBOL and Enterprise Developer 2.1) and with `MF` alone; 4 before |
| `platform = "windows"` | 4 bytes |
| no `platform` | 4 bytes, and a program in which the size shows is refused |
| `P64`, `NOP64` or `RTNCODE-SIZE` as a directive, also as `DIALECT` sets it (`DIALECT"MF"`: `RTNCODE-SIZE"4"`) | what the directive says |

`platform = "unix"` also makes `CASE` the default for program names from level 16 and with `MF` alone ([the default on UNIX](program-names.md#the-default-on-unix)).

The size shows in `LENGTH OF` a pointer or of `RETURN-CODE`, in a group with a pointer in it which is displayed, moved, compared, written or passed, in what redefines a pointer, in 5 to 8 bytes `BY VALUE`, in `RETURN-CODE` as an argument of `CALL`, in a `RETURN-CODE` which is moved to a group or gets the bytes of one, and in a `RETURN-CODE` beyond 4 bytes. This program is refused with `not supported: NODE, whose length or contents depend on the size of a pointer, as addresses and RETURN-CODE have 8 bytes with P64, …`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NODE.
          05 NEXT-NODE POINTER.
          05 NODE-TEXT PIC X(6) VALUE "FIRST".
       PROCEDURE DIVISION.
           DISPLAY "a node has " LENGTH OF NODE " bytes"
           STOP RUN.
```

```
cobaltite run --dialect MF SIZES.cbl
```

Set [the platform](copybooks.md#set-the-platform) of your programs, for UNIX as `unix.toml`:

```
cobaltite run --dialect MF --rules unix.toml SIZES.cbl
```

| Platform | Output |
| --- | --- |
| `unix` | `a node has 000000014 bytes` |
| `windows` | `a node has 000000010 bytes` |

With `platform = "unix"` two uses of `RETURN-CODE` give another result than with 4 bytes, without a message:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHORT-TEXT PIC X(9).
       PROCEDURE DIVISION.
           MOVE 12 TO RETURN-CODE.
           MOVE RETURN-CODE TO SHORT-TEXT.
           DISPLAY "as text " SHORT-TEXT.
           CALL "TAKES" USING RETURN-CODE.
           STOP RUN.
       END PROGRAM CODES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAKES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC 9(9).
       LINKAGE SECTION.
       01 CODE-GIVEN PIC S9(9) COMP.
       PROCEDURE DIVISION USING CODE-GIVEN.
           MOVE CODE-GIVEN TO SHOWN.
           DISPLAY "as argument " SHOWN.
           GOBACK.
       END PROGRAM TAKES.
```

```
cobaltite run --dialect MF --rules unix.toml CODES.cbl
```

| Statement | With 4 bytes | With 8 bytes | What to do |
| --- | --- | --- | --- |
| `MOVE RETURN-CODE TO` a `PIC X(9)`, which gets the first 9 of 18 digits | `as text 000000012` | `as text 000000000` | Move it to a `PIC 9(9)` first, and that to the characters |
| `CALL` with `USING RETURN-CODE` and a parameter `PIC S9(9) COMP`, which gets the high 4 bytes | `as argument 000000012` | `as argument 000000000` | Describe the parameter as `PIC S9(18) COMP` |

For programs which have to keep 4 bytes, set `NOP64` or `RTNCODE-SIZE"4"` instead: both statements then give what they give with 4 bytes.

**`CALL` with `GIVING` or `RETURNING` and an item of 4 bytes stops the run with `platform = "unix"`.** The called program gives back the system area, which has the size of an address, so 8 bytes there. Older versions of Cobaltite took 4 bytes and showed `answer +0000000007`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ANSWER PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "GIVES" GIVING ANSWER.
           DISPLAY "answer " ANSWER.
           STOP RUN.
       END PROGRAM ASKS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE.
           GOBACK.
       END PROGRAM GIVES.
```

```
cobaltite run --dialect MF --rules unix.toml ASKS.cbl
```

```
GIVES gives back 8 bytes, but ANSWER after RETURNING has 4
```

- **Remedy:** describe the item as `PIC S9(18) COMP-5`, or leave out `GIVING` and use `RETURN-CODE` after the `CALL`. The run then ends with the status 7, as `STOP RUN` gives `RETURN-CODE` to the system; `MOVE 0 TO RETURN-CODE` before it gives 0. For 32-bit programs set `NOP64`, which gives the old result.
- `RTNCODE-SIZE"4"` does not help here: the system area keeps the size of an address.
- For the item after `GOBACK GIVING` and `EXIT PROGRAM GIVING` see [the item has another size](status.md#the-item-has-another-size).

- **Who gets another result:** programs with `platform = "unix"` and without `P64`. Groups with a pointer are longer, `RETURN-CODE` has 18 digits in `DISPLAY`, the two statements of the table give other values, and `LITVAL-SIZE` is refused: take it out, or set `NOP64`. For 32-bit programs (`cob32`, `COBMODE=32`) set `directives = ['NOP64']` under `[source]` in `cobaltite.toml`.
- **Who is refused:** programs without `platform` in which the size shows. A program which only sets, compares and passes pointers runs as before, also with records which point to one another. Refused too is a `MOVE` to `RETURN-CODE` of characters which can be more than 31, such as a `PIC X(80)`, or of a character function, such as `FUNCTION TRIM(X)`, as they are compared with 4 bytes only up to 31 digits: move them to a `PIC S9(18) COMP-5` first and that to `RETURN-CODE`, or set the platform.
- **Programs with IBM MQ:** the copybooks `CMQODV`, `CMQODL`, `CMQPMOV` and `CMQPMOL` have pointers in them, but `CALL "MQOPEN"`, `"MQPUT"` and `"MQPUT1"` run without `platform`: they take version 1 of MQOD and MQPMO, which ends before the first pointer. Refused without `platform` are the other uses of the whole group, such as `MOVE`, `DISPLAY`, `LENGTH OF` or `BY CONTENT`, a `CALL` with the name in an item, and a program of your own with the name `MQOPEN`, `MQPUT` or `MQPUT1`. Set the platform, or `NOP64` for 32-bit programs.
- **Who is told:** programs without `platform` which show `RETURN-CODE` in `DISPLAY` or move it to characters. `check`, `run`, `compile` and `java` warn: `RETURN-CODE` has 9 digits there, and 18 with 8 bytes. In a longer item only leading zeros differ, but a `PIC X(9)` gets the first 9 of 18 digits, zeros for a small value. `check` also warns once for each record with a pointer in it. Set the platform.
- **What is not told without a platform:** characters passed to a parameter which is a group with a pointer. What is behind the pointer is read as with 4 bytes.
- **A pointer in `PIC X(4)` or `S9(9) COMP-5`:** with 8 bytes the called program writes over the item behind it. Describe the parameter as `POINTER`.
- **Objects passed as `SELF`, `SELFCLASS` or a class, with `P64`:** a method gets them now, also the exception handler of `raiseException`, and what it gives back is not lost. Older versions of Cobaltite passed a null object there. An object reference has 4 bytes in both modes (HRLHLHPDF40Q). Nothing to do, but take out what you wrote to get around it.
