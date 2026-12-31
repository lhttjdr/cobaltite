# When a `CALL` or `INVOKE` gives back another value (`RETURNING`, `GIVING`)

What to know when a program with the dialect Micro Focus gives another result after `CALL ... RETURNING`, `CALL ... GIVING` or `INVOKE ... RETURNING`, or in `RETURN-CODE`, than with an earlier Cobaltite.

Related: [the rules, with the evidence](../dialects/compatibility/execution.md) · [the status of a run](status.md) · [all docs](../README.md)

## The subscript of the item changes in the called program

**The value goes to the element which the subscript names before the `CALL`.** Subscripts are evaluated once, as the first step of the statement (ANSI X3.23-1985, 4.3.8, page IV-18). Earlier, `cobaltite run` and compiled programs took the element which it names when the program has come back, and so did Java for a `GLOBAL` or `EXTERNAL` subscript.

- Affected: Micro Focus, `RETURNING T(I)` or `GIVING T(I)` where the called program changes `I`, as an argument, a `GLOBAL` or an `EXTERNAL` item.
- Where `I` is out of range before the `CALL`, as 0, and the called program sets a right one, `run` and compiled programs now end at the `CALL`: `a subscript of T is 0, and has to be from 1 to 3`. The remedy is the same.
- Not affected: an item of the `LINKAGE SECTION` whose address the called program sets.
  - The called program gives the value with `GOBACK GIVING`, `EXIT PROGRAM GIVING` or in `RETURN-CODE`: it goes to where the item is after the `CALL`.
  - The called program has `RETURNING` in its header: its item is the storage which the item has at the `CALL` (HRLHLHDPF602), so the value stays there. Without an address at the `CALL` the run ends there: `L is used, but it has no address`.
- Affected the other way round: IBM and GnuCOBOL, a compiled program whose `CALL` is answered only by the [description of the input](input/README.md), and `calls.sets` has the subscript. The value now goes to the element which the subscript names after the `CALL`, as with `run`; earlier to the one before.
- Not affected: IBM, where the value is moved after the `CALL` by the rules of `MOVE`, to the element which the subscript names then (Enterprise COBOL 6.4 Language Reference, pp. 323 and 401), and the dialects of GnuCOBOL, as cobc 3.2 does the same.

```cobol
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 2 TO T(2).
           MOVE 3 TO T(3).
           CALL "NEXTONE" USING I RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       PROGRAM-ID. NEXTONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           ADD 1 TO N.
           GOBACK RETURNING 7.
       END PROGRAM NEXTONE.
```

| Result | shown |
| --- | --- |
| now | `T(2) +0000000007, T(3) +0000000003` |
| earlier, `run` and compiled | `T(2) +0000000002, T(3) +0000000007` |

**What to do:** to have the element of the new subscript, give the value to an item without a subscript and write `MOVE` after the `CALL`: `RETURNING R` and `MOVE R TO T(I)`. This gives the same result with every compiler.

## The subscript of the item after `RETURNING` of `INVOKE` changes

**The value goes to the element which the subscript names before the `INVOKE`** (ANSI X3.23-1985, 4.3.8, page IV-18), with `run`, compiled and in Java.

- Affected: Micro Focus, `INVOKE ... RETURNING T(I)` where `I` is an `EXTERNAL` item, or another one which these can reach, and is changed by
  - the initialization of the class, at the first `INVOKE` of it; or
  - a method in COBOL which the class library asks, as "hash" and "equal" of the keys of a Dictionary.
- Not affected: a method in COBOL which changes `I` itself, without one of these. The value went to the element of before the `INVOKE` already.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 G.
          05 T PIC 9(3) VALUE 1 OCCURS 3.
       PROCEDURE DIVISION.
           MOVE 2 TO I.
           INVOKE Counter "seven" RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           ADD 1 TO I.
           EXIT PROGRAM.
       CLASS-OBJECT.
       METHOD-ID. "seven".
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION RETURNING L.
           MOVE 7 TO L.
           EXIT METHOD.
       END METHOD "seven".
       END CLASS-OBJECT.
       END CLASS Counter.
```

| Result | shown |
| --- | --- |
| now | `T(2) 007, T(3) 001` |
| earlier | `T(2) 001, T(3) 007` |

**What to do:** to have the element of the new subscript, give the value to an item without a subscript and write `MOVE` after the `INVOKE`: `RETURNING R` and `MOVE R TO T(I)`.

## `RETURN-CODE` in a compiled Micro Focus program

**After a `CALL` without `GIVING`, `RETURN-CODE` has the number which the program gave back, whatever its usage is** (HRLHLHPDF804). `run`, compiled programs and Java do the same. Earlier, a compiled program read the bytes of the item as `COMP-5`, or ended with a message where they were characters or an address.

- Affected: programs made with `cobaltite compile` whose called program has `GOBACK GIVING` or `EXIT PROGRAM GIVING` of an item which is not `COMP-5`, or is `COMP-5` with decimals.
- Not affected: `COMP-5` without decimals, an integer, `RETURN-CODE`, and a `CALL` with `GIVING`.
- Characters or an address which are no number end the run with error 163.

```cobol
       PROGRAM-ID. COUNTER.
       PROCEDURE DIVISION.
           CALL "COUNTALL".
           DISPLAY RETURN-CODE.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM COUNTER.
       PROGRAM-ID. COUNTALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(9) COMP VALUE 300.
       PROCEDURE DIVISION.
           GOBACK RETURNING N.
       END PROGRAM COUNTALL.
```

| Result | shown |
| --- | --- |
| now | `+000000300` |
| earlier, compiled | `+738263040` |

**What to do:** nothing, unless a program or a script allows for the wrong number: take that out.

## The item has no address, in Java

**A translated program now ends at the `CALL` or `INVOKE`, before the called program or method runs, as with `run` and compiled programs.** With `RETURNING` in the header of the called program its item is the storage of the item of the `CALL` (HRLHLHDPF602), so that has to be there first.

- Affected: Micro Focus, Java, `RETURNING` or `GIVING` an item of the `LINKAGE SECTION` whose record has no address, or whose storage was given back or is too short for the item.
- Also a program which ended well: the called program never names its item after `RETURNING`, or ends with `STOP RUN`. It now ends with the message.
- Not affected: `ON EXCEPTION` and `ON OVERFLOW` where there is no such program; a called program without `RETURNING` in its header, whose value is stored when it has come back; the other dialects.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC 9(3) VALUE 0.
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO NULL.
           CALL "NEXTNO" RETURNING L.
           DISPLAY L.
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTNO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "number.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-REC PIC 9(3).
       LINKAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION RETURNING N.
           OPEN OUTPUT F.
           MOVE 7 TO F-REC.
           WRITE F-REC.
           CLOSE F.
           MOVE 7 TO N.
           GOBACK.
       END PROGRAM NEXTNO.
```

| Result | shown |
| --- | --- |
| now | `L is used, but it has no address`; `number.dat` is not written |
| earlier, Java | `a record is used, but it has no address`; `number.dat` was written before |

**What to do:** give the record storage before the `CALL`: `SET ADDRESS OF L TO ADDRESS OF W` instead of `TO NULL`. The example then shows `007`. Translate again.
