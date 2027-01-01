# What COPY REPLACING and REPLACE change (Micro Focus)

Which text of a program `REPLACE` and `COPY … REPLACING` change, up to where, and what to do where Cobaltite refuses it.

Related: [when a copybook is not found](copybooks.md) · [execution, by dialect](../dialects/compatibility/execution.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**A program is affected if it relies on `REPLACE` beyond the end of a program, in a comment-entry, or on a part of an operator, or if it has one of the forms below.** What is replaced follows the pages of the Language Reference. This program has each case:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       AUTHOR. REPLACE ==AMOUNT== BY ==TOTAL==.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC 9(3) VALUE 7.
       01 SHORT-NAME PIC X(4) VALUE "abcd".
       PROCEDURE DIVISION.
           REPLACE ==(1:2)== BY ==(3:1)==
                   ==>== BY ==<==
                   =="old"== BY =="new"==.
           DISPLAY SHORT-NAME(1:2).
           IF AMOUNT >= 6 DISPLAY "large" ELSE DISPLAY "small" END-IF.
           DISPLAY "old".
           DISPLAY "it"
      -    "s".
           CALL "TAIL".
           STOP RUN.
       END PROGRAM ORDERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAIL.
       PROCEDURE DIVISION.
           DISPLAY "old".
           GOBACK.
       END PROGRAM TAIL.
```

```
cobaltite run --dialect MF --preprocess ORDERS.cbl
```

```
c
large
new
it"s
old
```

| Text | What happens | Another result until now | Page |
| --- | --- | --- | --- |
| `REPLACE` after `END PROGRAM` of a separately compiled program, also one on a line with the sentence before it (`GOBACK. END PROGRAM ORDERS.`) | It ends there. Write it again in the next program | `new` in the last line | HRLHLHCOMP03 |
| `REPLACE` or `COPY` in a comment-entry, as after `AUTHOR.` | A part of the comment. With `OSVS` or `DOSVS`, `COPY` is processed | It was carried out | HRLHLHCOMP03, HRLHLHCOMP02, HRLHLHDDVS01 |
| `==(1:2)==`, `==W(1:==` | A colon is a text-word of its own, so they match | They did not match | HRLHLHGLOS01, HRLHLHCLANU904 |
| `==:TAG==`, `==TAG:==` and `==:==` with `:TAG:` | They match, as `:TAG:` is three text-words. `==:TAG:==` and `==TAG==` match as before | `==:TAG==` did not match, and `==:==` only the second colon | HRLHLHCLANU904 |
| `==>==` with `>=`, `==*==` with `**` | Not replaced: `>=`, `<=`, `<>` and `**` are one text-word each | `<=` | HRLHLHGLOS01 |
| `==W==` with `W_A`, `==pid==` with `#pid`; the same in `COPY … REPLACING` | Not replaced: `_`, and `#` before a name, are a part of the text-word | `V_A` for `==W== BY ==V==`; `#"z"`, which was refused | HRLHLHCLANU005, tzq1742952433174 |
| `"it"` with `"s"` on a line with a hyphen | The literal `"it""s"`, with a quotation mark in it | `its` | HRLHLHCPRO01U070 |
| `/* it's */` in `EXEC SQL` | A comment | Refused | GUID-EA15DD4C |

- **Other dialects:** [where `REPLACE` ends](#end-of-replace) depends on the dialect, and in a comment-entry it is a part of the comment in every one. The rows of `_` and of `:TAG:` hold for every dialect, so `==W==` leaves `W_A` as it is with `GC`, `IBM` and `RM`, too. The `#` counts for Micro Focus alone. The pages and measurements are in [REPLACING and REPLACE](../dialects/compatibility/execution.md#text-words-of-replacing-and-replace).
- **Remedy** where a program needs the old result: write the whole name, as `==W_A== BY ==V_A==`, or `LEADING ==W== BY ==V==`; write `==>=== BY ==<===` for the whole operator, and leave out the hyphen and the second pair of quotation marks, or write `"it" & "s"`, for a literal in two parts.

## REPLACE in EXEC SQL

**With Pro\*COBOL a program is refused if its `REPLACE` changes, makes or takes away text of `EXEC SQL … END-EXEC`, also of `EXEC ORACLE`, `EXEC TOOLS` and `EXEC IAF`.** The guide of Pro\*COBOL tells of `COPY` alone (GUID-0499C071), its README files name `REPLACE` only for errors in reading its syntax (bugs 706521, 903909 and 7288085), and the page of the CP preprocessor only that it returns information on the effects of `REPLACE` (HRPPRHPREP0F). No page tells whether Pro\*COBOL reads the text before or after `REPLACE`, so this is the point `USR013`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEANUP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       PROCEDURE DIVISION.
           REPLACE ==WORK_T== BY ==ORDERS_T==.
           EXEC SQL DELETE FROM WORK_T END-EXEC.
           STOP RUN.
```

```
cobaltite check --dialect MF --sql oracle --preprocess CLEANUP.cbl
```

```
not supported: REPLACE of text in EXEC SQL, at CLEANUP.cbl:8:33
```

```
cobaltite check --dialect MF --sql oracle --unspecified USR013=unguaranteed --preprocess CLEANUP.cbl
```

- **Remedy:** write the name in the SQL, or end the `REPLACE` before it with `REPLACE OFF`.
- **To accept it,** the second command takes the replaced text, with a warning.
- **Over a copybook:** where `REPLACE` writes a block over text of a copybook of `COPY`, the program is refused at every level, also with `unguaranteed`: [EXEC SQL and COPY](input/procobol-options.md#procobol-exec-sql-in-replacing).
- **`REPLACE` of a copybook:** Pro\*COBOL does not see a `REPLACE` statement which itself is in a copybook of `COPY`. Where it changes a block or an entry of the program, that is refused at every level. Write `REPLACE OFF.` in the program before the block or the entry, and its text as it is to be.

**A host variable is refused for the same reason if `REPLACE` changes its entry**, that of a group which holds it, of an item in it, or of a level 78 in its `PICTURE` or `OCCURS`, or if it takes an item out of the group. Such a program ran with an earlier Cobaltite. The message names the file with its folder:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           REPLACE ==TEXT5== BY ==PIC X(5)==.
       01 CITY TEXT5.
           REPLACE OFF.
       PROCEDURE DIVISION.
           EXEC SQL SELECT C INTO :CITY FROM PLACES END-EXEC.
           DISPLAY CITY.
           STOP RUN.
```

```
not supported: the host variable CITY, whose entry is changed by REPLACE, at NAMES.cbl: line 7
```

- **Remedy:** write the entry as it is to be, here `01 CITY PIC X(5).`, or end the `REPLACE` before it with `REPLACE OFF`.
- **To accept it,** `--unspecified USR013=unguaranteed` takes the entry after `REPLACE`, with a warning, as before.
- **With COMP5=YES** each `COMP`, `COMP-4`, `BINARY` or `VARYING` item with such an entry is refused, also if no SQL statement uses it, and so is a `REPLACE` which takes a `COMP`, `COMP-4` or `BINARY` away, as `==COMP== BY ==COMP-3==`: [COMP5](input/procobol-options.md#procobol-comp5).
- **Not affected:** items which no SQL statement uses, without COMP5=YES, and a `REPLACE` which changes only other text, such as an item beside `CITY` in its group.

## Forms which are refused

**A program is affected if a `COPY` or `REPLACE` has a form which the pages forbid; it stops with a message before anything runs, and `check` tells it too.** For example:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LISTING.
       PROCEDURE DIVISION.
           REPLACE ==,== BY ====.
           DISPLAY "a", "b".
           STOP RUN.
```

```
cobaltite run --dialect MF --preprocess LISTING.cbl
```

```
not supported: REPLACE ==,==: the text to replace must not be a separator comma or semicolon alone (HRLHLHCOMP03)
```

- **Remedy:** take out the `REPLACE`, as a separator comma changes nothing, or replace it together with the words next to it.

| Form | What to write | Page |
| --- | --- | --- |
| `REPLACE` of `====`, or of spaces or comments alone; the same in `COPY … REPLACING` | The text to replace, with a text-word | HRLHLHCOMP03, HRLHLHCOMP02 |
| `REPLACE` of a comma or semicolon alone | The words around it too | HRLHLHCOMP03 |
| `LEADING` or `TRAILING` with a literal or with more than one text-word, as `LEADING ==:TAG:==`; also with `IBM` and `GC` for the second | A part of a word, and in its place one text-word or none; `==:TAG:==` without `LEADING` | HRLHLHCOMP02, HRLHLHCOMP03 |
| `COPY … REPLACING` in a copybook which a `COPY … REPLACING` copies | `REPLACING` in one of the two only | HRLHLHCOMP02 |
| A `COPY` or `REPLACE` statement which the replacing itself makes | The statement in the source | HRLHLHCOMP02, HRLHLHCOMP03 |
| Text in columns 8 to 11 of a line with a hyphen; `X` and the quote of `X"41"` on two lines (`N`, `G`, `H` too) | The text from column 12 on; both characters on one line | HRLHLHCPRO01U070 |
| `REPLACE` with a text-word of more than 322 characters in one of its texts; a literal counts with its quotation marks | A shorter one, or `COPY … REPLACING`, whose page has no such limit | HRLHLHCOMP03 |
| A line of free format with more than 256 bytes in UTF-8; with a release before 3.0, more than 250 characters, a double-byte one counted as two. A comment line may be longer | Two lines | HRLHLHINTR01U008 |

## Long lines in free format

**A source in free format is affected if one of its lines has more than 256 bytes in UTF-8, or, with a release before 3.0 in `--dialect`, more than 250 characters, a double-byte one counted as two.** The page of the format gives this as the longest line (HRLHLHINTR01U008).

- **Not checked before:** the whole line was read, and the program ran.
- **Now:** the program stops with a message before anything runs, and `check` tells it too.
- **Not affected:** comment lines, spaces at the end of a line, the other formats and other dialects.

This program has such a line:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

```
cobaltite run --dialect MF --format FREE TOTALS.cbl
```

```
not supported: a line of free format with 274 bytes, as a source line has at most 256 bytes in UTF-8 (HRLHLHINTR01U008)
```

- **Remedy:** break the line at a space between two words, outside a literal. No other text changes:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

It shows:

```
024
```

<a id="end-of-replace"></a>

## Where REPLACE ends, and what stands behind it on its line

**A program is affected if it relies on a `REPLACE` beyond `END PROGRAM`, or on one in a comment-entry, with any dialect.** What stands behind a `REPLACE` on its line is read as a line of its own: another `REPLACE`, `END PROGRAM`, `EXEC SQL` or a paragraph such as `AUTHOR.`

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       AUTHOR. SMITH. REPLACE =="net"== BY =="gross"==.
       PROCEDURE DIVISION.
           REPLACE =="EUR"== BY =="GBP"==. REPLACE OFF.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       REPLACE =="tax"== BY =="duty"==. END PROGRAM BILLS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
cobaltite run --dialect IBM --preprocess BILLS.cbl
```

```
net
EUR
tax
```

| Program | An earlier Cobaltite | Now |
| --- | --- | --- |
| Two `REPLACE`, or `REPLACE` and `REPLACE OFF`, on one line | Refused | Each is done |
| `REPLACE` and `END PROGRAM` on one line, then a second program; with a dialect of the first row below | The second program was replaced too: `duty` | `REPLACE` ends there |
| The same with `END PROGRAM` on its own line; with these dialects but Micro Focus, where it was right | `duty` | `REPLACE` ends there |
| `REPLACE` in a comment-entry; with every dialect, but with Micro Focus only in the two forms below, as the others were right | It was done: `gross` | A part of the comment |
| `REPLACE OFF. AUTHOR. SMITH.` on one line, and on the next line from column 12 on `REPLACE … .`; with every dialect. A paragraph or a program which began behind a `REPLACE` on its line was not seen | The second `REPLACE` was done | A part of the comment |
| `PROGRAM-ID. BILLS. REPLACE … .`, and on the next line `AUTHOR. SMITH. REPLACE OFF.`; with every dialect | `REPLACE OFF` was done | A part of the comment |
| `AUTHOR. SMITH.`, on the next line in column 8 `REPLACE … .`, and `REPLACE OFF.` behind it on the line; with every dialect. With Micro Focus also with `REPLACE OFF.` on the next line from column 12 on | `REPLACE OFF` was a part of the comment | It is done |
| `REPLACE` in columns 73 to 80 of fixed format, behind an entry | `Could not parse …`, and it ran | Not looked at |
| A period in column 73 of a `REPLACE` which goes on in the next line | Refused | It does not end the `REPLACE` |

| Dialect | Where `REPLACE` ends, unless another one comes first |
| --- | --- |
| Micro Focus, IBM Enterprise COBOL (also without `--dialect`), ISO 1985, Fujitsu, RM/COBOL, ACUCOBOL-GT, NonStop | At the `END PROGRAM` of the separately compiled program |
| GnuCOBOL, ISO from 2002 on, ILE COBOL, Hitachi | At the end of the source |

- **Remedy** where a program needs the old result: write the `REPLACE` again in front of the next program, and in front of the comment-entry:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       REPLACE =="net"== BY =="gross"==.
       AUTHOR. SMITH.
       PROCEDURE DIVISION.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       END PROGRAM BILLS.
       REPLACE =="tax"== BY =="duty"==.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
gross
EUR
duty
```
