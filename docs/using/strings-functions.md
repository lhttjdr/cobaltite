# When a function or a string statement is refused (Micro Focus)

What to change when a program of Micro Focus stops at `NUMVAL-F`, or is refused at `STRING`, `UNSTRING` or a function of characters.

Related: [semantic rules](../execution/semantic-rules.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

## NUMVAL-F of a number whose exponent has no sign

**The run stops at the statement; what it showed and wrote before stays.** Write the exponent with its sign: `1.5E+3`, not `1.5E3`.

- Affected: programs of Micro Focus which give `NUMVAL-F` a text such as `1.5E3`. A text without an exponent is not affected, nor are the other dialects.
- The old result was 1500; now there is none. The page of `NUMVAL-F` has the sign of the exponent as required (GUID-5166B535), and an argument of another form gives an undefined result (HRLHLHPDF790).
- The same holds for a number with an exponent and more than 16 digits before it, such as `12345678901234567E+0`: the page allows 16. The old result had all the digits. Write such a number without an exponent.
- `TEST-NUMVAL-F` tells it before: 0 if the text is a number, else the first place which is wrong, here 5.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT-X PIC X(8) VALUE "1.5E3".
       01 AMOUNT-N PIC 9(5)V99.
       PROCEDURE DIVISION.
           COMPUTE AMOUNT-N = FUNCTION NUMVAL-F(AMOUNT-X)
           DISPLAY AMOUNT-N
           GOBACK.
```

`run` gives the message:

```text
NUMVAL-F cannot get a number from "1.5E3   "
```

With `VALUE "1.5E+3"` it shows `0150000`.

## STRING, UNSTRING and functions with items the manual does not allow

**The program is refused before it runs: nothing is shown or written.** `check` reports each place as an error, and `run`, `compile` and `java` refuse the program with the same message.

- Affected: programs of Micro Focus, with one of the four forms below. Programs of other dialects are not affected.
- The rules of STRING, UNSTRING, REVERSE, UPPER-CASE and LOWER-CASE are in the manuals of Object COBOL 4.1, Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, and Visual COBOL and Enterprise Developer 2.1 to 12.0; that of TRIM in those of 7.0 to 12.0. The error is given for every dialect of Micro Focus.
- Where the size is not always the same, as of a group with `OCCURS DEPENDING ON`, a `POINTER` is not checked.
- A `COMP-5` or `COMP-X` item, and a `COMP` item with `NOTRUNC`, is measured by its bytes, not by its picture. The run still stops where a `COMP-5` or `COMP-X` item with a `PICTURE` of `9`s gets a position with more digits than its picture has: give it enough digits.

| Form | Result before | What to write | Page |
| --- | --- | --- | --- |
| `STRING ... INTO` a group | the group was filled as text | the part of the group, `ORDER-G(1:6)`, or an elementary item | HRLHLHPDFC07 |
| `POINTER` with too few digits for the size of the text and 1 more | it ran, and stopped where the position did not fit | an item with enough digits | HRLHLHPDFC07, HRLHLHPDFC0B |
| `DELIMITER IN` or `COUNT IN` of an `UNSTRING` without `DELIMITED BY` | the count was the size of the receiver | leave it out, or add `DELIMITED BY` | HRLHLHPDFC0B |
| `REVERSE`, `UPPER-CASE`, `LOWER-CASE` or `TRIM` of a number | its digits were taken as characters | an alphanumeric item which redefines it, or a part of it, `AMOUNT(1:4)` | HRLHLHPDF71A, HRLHLHPDF71H, HRLHLHPDF70S, GUID-9DE0BF67 |

This program is refused; before, it showed `AB12C3044321`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT)
           GOBACK.
```

The messages:

```text
ORDER-G is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (HRLHLHPDFC0B)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (HRLHLHPDFC0B)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
```

This one is accepted and shows the same:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G(1:6)
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE LENGTH OF ORDER-ID TO CNT
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT-X)
           GOBACK.
```

It shows:

```text
AB12C3044321
```

<a id="names-of-functions"></a>

## A name of the program which is that of a function

**A program with `FUNCTION ALL INTRINSIC` in its `REPOSITORY` paragraph is refused if it gives one of its own names, as that of an item, a condition, an index, a constant, a procedure, a file, a mnemonic name or an alphabet, the name of an intrinsic function.** The same holds for a function which the paragraph names with `INTRINSIC`. The page forbids it (HRLHLHPDF206).

- Affected: programs of Micro Focus with such a paragraph and such a name, from Net Express 3.1 and Server Express 2.0 on. In the versions before, the paragraph has no functions.
- Only the functions which Micro Focus has at the version set count: `CURRENCY-SYMBOL` and `SUBSTITUTE` are free, and `ULENGTH` is free before level 18. For level 13 it is not known whether it has `BOOLEAN-OF-INTEGER` and `INTEGER-OF-BOOLEAN`, so these two names are refused there with a message which says so.
- A program contained in the one with the paragraph is affected too.
- Other programs are not affected: without the paragraph `RANGE` is a name as any other.

This program is refused before anything runs:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           FUNCTION ALL INTRINSIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RANGE PIC 9(3) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY RANGE
           GOBACK.
```

```text
RANGE cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)
```

Give the item another name, or name only the functions which the program uses without the word `FUNCTION`. With this paragraph it shows `007`:

```cobol
       REPOSITORY.
           FUNCTION UPPER-CASE INTRINSIC.
```
