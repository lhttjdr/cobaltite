# Results which differ from those of an earlier Cobaltite

Which programs compute, write or show something else than with an earlier Cobaltite, and what to do.

Related: [semantic rules](../execution/semantic-rules.md) · [Java translation](../translation/java.md) · [all docs](../README.md)

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Dialects of the IBM mainframe: [a result on the way with more than 30 digits](#more-than-30-digits-on-the-way), or 31 with `ARITH(EXTEND)` | `ON SIZE ERROR`, or the run stopped; Java computed with all digits | Its first digits are lost, with a warning, and the run goes on | Change the order of the operations |
| GnuCOBOL: [`WRITE` or `REWRITE` of a record which is too short, or `REWRITE` of one which is too long](#a-record-which-is-too-short-or-too-long), while the file is not open for it | Status 44 | 48 for `WRITE`, 49 for `REWRITE`, 43 for a `REWRITE` without a `READ` | Test these statuses too |
| All other dialects: the same, and `WRITE` of a record which is too long | Status 44 | The run stops there with `UFI056` | Open the file first, or accept the statuses of GnuCOBOL with `--unspecified UFI056=unguaranteed` |
| Java: `WRITE` or `REWRITE` in an open file, where `OCCURS DEPENDING ON` makes the record too short | The record was written, status 00 | Not written, status 44, as with `run`; [Micro Focus and IBM stop the run](occurs-count.md) | Translate again, and write the files again |
| Java: [`ON EXCEPTION` and `NOT ON EXCEPTION`](#exceptions-of-environment-value) of `DISPLAY … UPON ENVIRONMENT-VALUE` or `ENVIRONMENT-NAME` | Micro Focus: neither was executed; GnuCOBOL: refused | Executed, as with `run` | Translate again |
| Java: [`PIC N` items](#national-characters-in-java) compared with `ZERO` or `SPACE`, in class conditions, reference modification, `STRING`, `UNSTRING` and `INSPECT` | Bytes were taken for characters | Each national character is one position, as with `run` | Translate again |
| Java: [`DIVIDE … REMAINDER` with `P` in the `PICTURE` of the quotient, but not for the IBM mainframe, nor with `ARITHMETIC"VSC2"` of Micro Focus](#a-remainder-after-a-quotient-with-p) | Another remainder | That of what the quotient has | Translate again |
| Java: [an index-name with `INIT-BY-TYPE`](#the-first-value-of-an-index-name) of Micro Focus | Another value | 1 | Translate again |
| Java: [the bytes which `SYNCHRONIZED` leaves free](#bytes-which-synchronized-leaves-free) | A space for X'00' | As with `run` | Translate again |
| Java: a dialect of the IBM mainframe, [a `MOVE` to a part of a record area](#the-rest-of-a-record-area) after a shorter record was read | The rest was taken as defined | The run stops where the rest is used, as with `run` | Read only what the record has, or fill all of it |
| Java: [a program whose class would have the name of one of Java](#names-of-classes-of-java) which the translation uses, such as `SHORT`, `INTEGER` or `LOCAL-DATE` | javac refused the classes | The class has a number, `Short2` or `LocalDate2` | Start the class with the number |

## More than 30 digits on the way

**With `ARITH(COMPAT)` a result on the way to that of a statement has 30 digits at most. One with more loses its first digits, and that is no size error.** The Programming Guide of Enterprise COBOL 6.5 tells how many digits each step carries, and that "the program continues running" (Appendix A, pp. 837-840). `ON SIZE ERROR` "applies only to final results, not to any intermediate results" (Language Reference 6.4, p. 297).

The product in the first statement has 31 digits, so its first digit is lost. The second statement divides first:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

With `--dialect IBM` it shows

```text
000000000000000005
000020000000000005
```

and this warning, once in a run:

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

Divide before you multiply. `CBL ARITH(EXTEND)` in the first line gives 31 digits, and the first statement is right with it too; `cobaltite java` refuses that option.

A power (`**`) with more than 30 digits is not yet done so: it is still a size error, since the page does not tell how many digits its internal results have.

## A record which is too short or too long

**In GnuCOBOL the state of the file comes before the length of the record.** `WRITE` to a file which is not open for output gives 48, whatever the length is. Only where the record could be written or replaced, one with too few characters gives 44. This is measured with cobc 3.2.

ISO leaves the choice to the implementor, and the manuals of IBM and Micro Focus do not tell it. So in all other dialects the run stops where both hold, with [`UFI056`](../unspecified-behaviour.md).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

With `--dialect GC`, or with `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed`, this shows the lines below. An earlier Cobaltite had 44 in the first one, and Java had 00 in the second one. With `--dialect MF --unspecified URR060=unguaranteed` it shows 48 and 00: there only the number of `RECORD VARYING … DEPENDING ON` can give a length which is not valid.

Without `URR060=unguaranteed` the run stops at the first `WRITE` with `--dialect MF` or `IBM`: the number of occurrences is [below the first number of `OCCURS`](occurs-count.md).

```text
48
44
```

**A record which is too long is affected too.** Here `N` gives 9 characters where the file has 5 at most:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

With `--dialect MF` or `IBM` the run stops at the first `WRITE` with `UFI056`, where an earlier Cobaltite had 44 three times. With `--unspecified UFI056=unguaranteed` it shows this:

```text
48
49
44
```

## Exceptions of ENVIRONMENT-VALUE

**In Java the phrases of a `DISPLAY` for the environment are executed.** A value for which no name was chosen is the exception (HRLHLHPDF80D).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

With `--dialect GC` or `MF` it shows this; Java showed two empty lines for Micro Focus:

```text
no name
set    
```

## National characters in Java

**In Java each character of a `PIC N` item is one position.** `ZERO` and `SPACE` are as long as the item (Language Reference of Enterprise COBOL 6.4, pp. 75, 277 and 358).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

With `--dialect IBM` it shows this; Java showed `not zero`, `not bc` and `8`:

```text
zero
bc
4
```

## A remainder after a quotient with P

**In Java the remainder is that of the quotient which the item has.** The quotient 176 is 100 in `PIC 9(3)PP`, and 1234 - 7 * 100 is 534. For the IBM mainframe nothing changes: there the quotient is in an intermediate field, and the remainder is 2 (p. 338). Nor does it with `$SET ARITHMETIC"VSC2"` of Micro Focus, which computes as the mainframe does.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

With `--dialect GC` it shows this; Java showed `00100 002`. With `--dialect MF` it shows `001 534`:

```text
00100 534
```

## The first value of an index-name

**In Java an index-name in the `WORKING-STORAGE SECTION` starts with 1 if `INIT-BY-TYPE` is on** (GUID-FC6FFD2F).

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

With `--dialect MF` it shows this; Java showed `538976288`:

```text
000000001
```

## Bytes which SYNCHRONIZED leaves free

**In Java the free bytes are those of `run`.** This program shows them as periods where they are X'00':

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

With `--dialect GC` or `IBM` it shows this; Java showed `N ..`:

```text
N...
```

## The rest of a record area

**In Java a `MOVE` to a part of a record area does not make the rest of it defined.** After a shorter record it "is undefined" (Language Reference of Enterprise COBOL 6.4, p. 429), and the run stops where it is used.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

With `--dialect IBM` the first `DISPLAY` shows this, and the second one stops the run; Java showed the rest as spaces:

```text
ABCXY
```

The message:

```text
R is used, but READ left it undefined
```

## Names of classes of Java

**A program whose class would hide one of Java which the translation uses gets a class with a number after the name.** The COBOL name stays: `CALL` and the messages have it.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

Translate it and start the class with the number:

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

It shows:

```text
today
```
