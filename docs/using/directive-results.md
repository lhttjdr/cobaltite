# When a program gives another result with its directives (Micro Focus)

Who is affected, the old and the new result, and what to do.

Related: [what each directive does](../dialects/compatibility/option-effects.md) · [when a directive is refused](directives.md) · [a subscript outside its table](table-bounds.md) · [all docs](../README.md)

**These programs follow the pages of the directives now; look for them before you compare results with an older version of Cobaltite.**

| Program | Before | Now |
| --- | --- | --- |
| [`RETURN-CODE` passed `BY REFERENCE`](#return-code-as-a-parameter) | its bytes were in the order of the machine | the highest byte is first, as in `COMP` |
| [`INIT-BY-TYPE` with `DEFAULTBYTE"0"`](#init-by-type-with-defaultbyte0) | no effect: all items were `X"00"` | spaces, zero or 1, by the type |
| [`ENTRY` with `STICKY-LINKAGE"1"`](#entry-with-sticky-linkage1) | the run stopped at the parameter | the parameter of the call before is still there |
| [`RETURN-CODE` of a contained program](#return-code-of-a-contained-program) | it was that of the program around it | each program has its own, which is zero at first |
| [`LOCKING IS EXCLUSIVE` with `MS`](#locking-is-exclusive-with-ms) | two `OPEN INPUT` of one file had 00 | the second one has 9/065 |
| [What sets `DBSPACE` and `DBCS`](#dbspace-with-products-of-level-8-and-9), with every product | `VSC2`, `VSC2"4"`, `COBOL370"1"`, `ENTCOBOL`, `OS390` and `MVS` set neither; level 8 started with `DBSPACE` | they set both; level 8 starts with `NODBSPACE`; `MF"n"` leaves it at levels 8 and 9 |

## RETURN-CODE as a parameter

**`RETURN-CODE` is `COMP`, so a program which gets it as a parameter needs `COMP` and not `COMP-5`** (HRCDRHCDIR5S, GUID-A34A0AD2). Affected are programs with `CALL ... USING RETURN-CODE` where the other program has `COMP-5`; the value 1 is 16777216 there:

```cobol
      $SET NOP64
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           MOVE 1 TO RETURN-CODE
           CALL "SHOW" USING RETURN-CODE
           MOVE 0 TO RETURN-CODE
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 CODE-IN PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING CODE-IN.
           DISPLAY CODE-IN
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
+0016777216
```

- **Remedy:** describe the parameter as `PIC S9(9) COMP`, or set `RTNCODE-TYPE"COMP5"`, with which `RETURN-CODE` is `COMP-5`. Both show 1.
- **Without a platform the size of `RETURN-CODE` is not known**, and this `CALL` is refused: give `NOP64` for 4 bytes, as here, or `platform` ([where the size shows](directives.md)). With 8 bytes the parameter is `PIC S9(18) COMP`.
- Parameters with `COMP` were wrong before, and are right now: nothing to do.
- With `RTNCODE-SIZE"2"` and `RTNCODE-TYPE"COMP5"` the parameter is `PIC S9(4) COMP-5`; before it was read as `COMP`.
- Not affected: `RETURN-CODE` after a `CALL`, the status of the run, and `CALL ... GIVING`.

## INIT-BY-TYPE with DEFAULTBYTE"0"

**`INIT-BY-TYPE` holds whatever `DEFAULTBYTE` is** (GUID-FC6FFD2F). Affected are programs with `INIT-BY-TYPE` and `DEFAULTBYTE"0"`, which `CHARSET"EBCDIC"` and `MS` set too, and Java programs with `INIT-BY-TYPE` and `INDEXED BY`:

```cobol
      $SET CHARSET"ASCII" DEFAULTBYTE"0" INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME PIC X(5).
       01 COUNTER PIC 9(3).
       PROCEDURE DIVISION.
           IF CUSTOMER-NAME = SPACES
               DISPLAY "NO NAME"
           ELSE
               DISPLAY "A NAME"
           END-IF
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           STOP RUN.
```

```
NO NAME
001
```

- Before, the program showed `A NAME` and stopped or went wrong at `ADD`, as `COUNTER` was `X"000000"`.
- In Java an index of a table starts with 1 now, as in `run` and in a compiled program.
- **Remedy** where `X"00"` is needed: take `INIT-BY-TYPE` away, or give the items `VALUE LOW-VALUES`.

## ENTRY with STICKY-LINKAGE"1"

**A call of an `ENTRY` without `USING` leaves the parameters of the program linked** (HRCDRHCDIR6S). Only the parameters of the entry point which is called are linked anew. Before, the run stopped at `LINK-1` in `ENT`:

```cobol
      $SET STICKY-LINKAGE"1"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           CALL "SUB" USING PARAM
           CALL "ENT"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LINK-1 PIC X.
       PROCEDURE DIVISION USING LINK-1.
           DISPLAY "SUB " LINK-1
           EXIT PROGRAM.
       ENTRY "ENT".
           DISPLAY "ENT " LINK-1
           EXIT PROGRAM.
       END PROGRAM SUB.
```

```
SUB a
ENT a
```

- Nothing to do. A call of `SUB` without a parameter unlinks `LINK-1`, as before.
- After a call which passed the parameter `BY CONTENT`, `run` stops at the call of the `ENTRY`; a compiled program and Java refuse the program before the run. Pass it `BY REFERENCE`.
- A compiled program and Java also refuse it where a copy could reach it: a program in between passes on what it got `BY CONTENT`, or a `CALL` with a copy (`BY CONTENT` or of a literal) has the name of the program in an item. Write that name as a literal. Copies which only other programs get do not matter.

## RETURN-CODE of a contained program

**A program in another program has a `RETURN-CODE` of its own, as a separate program has** (HRLHLHCLANU020). It is zero when the program is first entered, keeps its value until the next `CALL`, and goes to the `RETURN-CODE` of the calling program when the program comes back. **The exit status can change:** this program ended with 8 before, and ends with 0 now:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RESULT PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           MOVE 8 TO RETURN-CODE
           CALL "CHECKS"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKS.
       PROCEDURE DIVISION.
           IF RETURN-CODE = 8
               DISPLAY "AN ERROR BEFORE"
           ELSE
               DISPLAY "NO ERROR BEFORE"
           END-IF
           GOBACK.
       END PROGRAM CHECKS.
       END PROGRAM MAIN.
```

```
NO ERROR BEFORE
```

- **Who is affected:** programs for Micro Focus with contained programs, where `RETURN-CODE` is set before the `CALL` of the contained one and read in it or after it. The contained program does not need the name: when it comes back without having set anything, the calling program has 0, and with `STOP RUN` there the exit status is 0.
- **Remedy, to keep the value of the calling program:** `CALL "CHECKS" GIVING RESULT`. `RETURN-CODE` of `MAIN` stays 8, and so does the exit status.
- **Remedy, to read the value in the contained program:** move it to an item, and pass that with `USING`, or make the item `GLOBAL`.
- To end with a value from a contained program: `STOP RUN GIVING 8`, or `MOVE 8 TO RETURN-CODE` there.
- Not affected: a contained program which sets `RETURN-CODE` and comes back, after which the calling program reads it. For IBM and GnuCOBOL there is one `RETURN-CODE` for all of them, as before.

## LOCKING IS EXCLUSIVE with MS

**A file with `LOCKING IS EXCLUSIVE` or `NO LOCKING` is open once, also for `INPUT`** (HRLHLHPDF61F, HRLHLHDMSO01U913, HRLHLHDMSO01U914). Before, both `OPEN` had 00 here:

```cobol
      $SET MS"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RATES-A ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               LOCKING IS EXCLUSIVE
               FILE STATUS IS STATE.
           SELECT RATES-B ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               FILE STATUS IS STATE.
       DATA DIVISION.
       FILE SECTION.
       FD RATES-A.
       01 RATE-A PIC X(5).
       FD RATES-B.
       01 RATE-B PIC X(5).
       WORKING-STORAGE SECTION.
       01 STATE PIC X(2).
       PROCEDURE DIVISION.
           OPEN OUTPUT RATES-A
           CLOSE RATES-A
           OPEN INPUT RATES-A
           DISPLAY "FIRST " STATE
           OPEN INPUT RATES-B
           IF STATE = X"3941"
               DISPLAY "SECOND 9/065"
           ELSE
               DISPLAY "SECOND " STATE
           END-IF
           STOP RUN.
```

```
FIRST 00
SECOND 9/065
```

- **Who is affected:** programs with `MS` and one of these phrases in a `SELECT` or an `OPEN`, whose file is open `INPUT` a second time meanwhile: by another `SELECT`, in a program which was called, by `USING` of `SORT`, or in another run. Without `FILE STATUS` the run ends with `failed with the status 9/065`. It does not matter which of the two has the phrase.
- **Two runs which read one file by two hard links** follow the rule too, also with `LOCK MODE IS EXCLUSIVE`, `SHARING WITH NO OTHER` or `WITH LOCK` and without `MS`: the second `OPEN INPUT` had 00 before.
- **Remedy, if both only read:** take the phrase away in both. A relative or indexed file can have `LOCKING IS AUTOMATIC` instead, in the `SELECT` or in the `OPEN`.
- **Remedy, if one is to have the file alone:** `CLOSE` it before the other one opens it.
- **An `EXTERNAL` file** needs the phrase in all programs which have it, or in none. Else the `CALL` of the second program ends the run, and the message has `whether it is shared with no other (LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE, SHARING WITH NO OTHER) is not the same for the EXTERNAL file`; Java refuses it before the run, with `not supported in Java: the EXTERNAL file` in the message. Before, such programs ran.
- Not affected: line sequential files; files without the phrase; and `I-O`, `EXTEND` and `OUTPUT`, which had 9/065 before. In Object COBOL 4.1 and the levels up to 10 two files of one run both open it; another run has 9/065 there too.

## DBSPACE with products of level 8 and 9

**With `--dialect MF:LEVEL-8` `SPACE` is two single-byte spaces in a DBCS item, unless a directive sets `DBSPACE`** (help of Microsoft COBOL 5.0; [which directive does](../dialects/compatibility/option-effects.md#dbspace-by-product)). Before, this program showed `DOUBLE-BYTE SPACES`:

```cobol
      $SET DBCS"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KANJI PIC G(2) DISPLAY-1.
       01 KANJI-BYTES REDEFINES KANJI PIC X(4).
       PROCEDURE DIVISION.
           MOVE SPACE TO KANJI
           IF KANJI-BYTES = X"20202020"
               DISPLAY "SINGLE-BYTE SPACES"
           ELSE
               DISPLAY "DOUBLE-BYTE SPACES"
           END-IF
           STOP RUN.
```

```
SINGLE-BYTE SPACES
```

```console
$ cobaltite run --dialect MF:LEVEL-8 --rules MF --encoding Shift_JIS main.cbl
```

- **Who is affected:** programs run as `MF:LEVEL-8` without `DBSPACE`, `DBCS"2"`, `SAA`, `VSC2` or `COBOL370`, which have DBCS items; and programs run as `MF:LEVEL-9` with `NODBSPACE` and `MF"n"`, for which `NODBSPACE` counts now, or with `MF"7"` or lower, for which `DBSPACE` stays now.
- **With every product:** `VSC2` without a value, `VSC2"4"`, `COBOL370"1"` and `COBOL370"2"`, and from level 12 on `ENTCOBOL`, `OS390` and `MVS`, behind `NODBSPACE`, `NODBCS` or another `DBCS`. They set `DBSPACE` (HRCDRHCDIR76, HRCDRHCDIR8L, HRCDRHCDIR9D, HRCDRHCDIR91, HRCDRHCDIR8Y), so `SPACE` is double-byte now, and a double-byte space in the source stays; before, `NODBSPACE` counted. Remedy: write `NODBSPACE` behind them.
- **They set `DBCS` too:** `VSC2` sets `DBCS"2"`, the others `DBCS"3"`. A program with `PIC N` and `VSC2` or `VSC2"4"` ran before with `DBCS"3"` in front of them, or with no `DBCS` where `DBCS"3"` is the default: on Windows (HRCDRHCDIR2I), and on UNIX with `UDI007` at `unguaranteed`. It is refused now, with `as PIC N and N literals of DBCS come with DBCS"3"` in the message. Remedy: write `DBCS"3"` behind `VSC2`.
- **Levels 7 and 8:** `VSC2"2"` sets `DBCS"1"`, and a program with `PIC G` which ran is refused with `as DBCS"1" is that of older versions of the compiler`. Remedy: write `DBCS"3"` behind it.
- **A directive or a value which the product does not have** is refused now, and the message tells what to write: `ENTCOBOL`, `OS390` and `MVS` up to level 11 (`which came with level 12`: leave it out), `COBOL370"2"` up to level 9 (`which came with level 10`: write `COBOL370`), `VSC2"4"` and `SAA` with a value up to level 7 (`which came with level 8`: write `VSC2"3"`, `SAA`). Before, the three dialects only reserved words there, and the values were taken.
- **Remedy at level 8:** `$SET DBSPACE` before the program, or `--directives DBSPACE`. The result is that of before.
- **Remedy for `MF"7"` at level 9:** add `NODBSPACE`.
- **A double-byte space in the source** stays as it is up to level 8, also with `NODBSPACE`: `CONVSPACE` came with level 9. Before, it became two single-byte spaces at levels up to 7, and at level 8 with `NODBSPACE`; in a source in UTF-8 the program was refused. `$SET CONVSPACE` and `NOCONVSPACE` are refused there now, with `which came with level 9`. Remedy: leave them out.
- Not affected: other directives with the other products, and `MF"8"` as a directive in a program of a later one.
