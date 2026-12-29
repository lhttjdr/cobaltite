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
