# When a function or a string statement is refused

What to change when a program of Micro Focus stops at `NUMVAL-F`, or is refused at `STRING`, `UNSTRING` or a function of characters. For IBM, ISO 1985, RM/COBOL and GnuCOBOL see [the section on them](#programs-of-ibm-iso-1985-rmcobol-and-gnucobol).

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

## STRING, UNSTRING and functions with items the manual of Micro Focus does not allow

**The program is refused before it runs: nothing is shown or written.** `check` reports each place as an error, and `run`, `compile` and `java` refuse the program with the same message.

- Affected: programs of Micro Focus, with one of the four forms below. Other dialects have [rules of their own](#programs-of-ibm-iso-1985-rmcobol-and-gnucobol).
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

<a id="approximate-functions"></a>

## Functions with an approximate result (UAR012)

**With ARITHMETIC"MF" a numeric function result has 39 digits, computed in the register of 40 digits and cut at the 39th digit. `MEAN`, `MEDIAN` and `MIDRANGE` run; ten functions are the point `UAR012` and refused by default; the six trigonometric functions are refused at every level.**

- Affected: programs of Micro Focus with ARITHMETIC"MF" which use one of these functions. Other dialects are not affected: there `MEAN(1 2 4) * 3` gives 7.0000 for IBM and 6.9999 for GnuCOBOL.
- `MEAN`, `MEDIAN` and `MIDRANGE` are defined by their pages (smh1742952184402, fzh1742952184503, alv1742952184588) and need no setting. `E` and `PI` are not points: their pages give their 18 decimals (xjn1742952182451, jaz1742952185536).
- `SQRT`, `LOG`, `LOG10`, `EXP`, `EXP10`, `VARIANCE`, `STANDARD-DEVIATION`, `ANNUITY`, `PRESENT-VALUE` and `RANDOM` are refused before the run at the default and at `measured`, as no page tells how many of their 39 digits are right or which numbers `RANDOM` gives ([behaviour no manual settles](../unspecified-behaviour.md)). Accept them with `--unspecified UAR012=unguaranteed`, or in `cobaltite.toml` with `cobaltite run --project . ROOT.cbl`; the warning names `UAR012` and `39-digits`, and the accuracy of the digits and the numbers of `RANDOM` are ours.
- `SIN`, `COS`, `TAN`, `ASIN`, `ACOS` and `ATAN` are refused at every level, also at `UAR012=unguaranteed`: their result is COMP-2, which is not implemented yet (HRLHLHCLANU038, pzm1742953020927).
- The 39th digit is cut, not rounded: the pages do not tell which, and the register truncates (HRLHLPDF603S005, zqh1742953045959).
- Exact numeric functions whose result has more than 39 digits are not yet decided: no page tells the cut or a size error above 39 digits.

Results which changed:

| Program | Before | Now |
| --- | --- | --- |
| `FUNCTION MEAN(1 2 4)` with ARITHMETIC"MF", default | refused (UAR012) | `     2.3333`, no setting |
| `(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` in `PIC 9V9(4)`, `UAR012=unguaranteed` | `10000` (1.0000, 38 threes) | `01000` (0.1000, 39 threes), also at default |
| `(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED` in `PIC 9(38)`, `UAR012=unguaranteed` | `41421356237309504880168872420969807857` (40 digits) | `41421356237309504880168872420969807856` (39 digits) |
| `FUNCTION SIN(1)` without `ROUNDED` in `PIC 9V9(17)`, `UAR012=unguaranteed` | runs, shows `084147098480789650` | refused at every level |

This program runs at the default and shows `     2.6667`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AVERAGE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION MEAN(1 2 5)
           DISPLAY SHOWN
           GOBACK.
```

This one is refused at the default with a message beginning `not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus`; the message goes on with the point `UAR012` and what was searched:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SQRT(2)
           DISPLAY SHOWN
           GOBACK.
```

The command `cobaltite run --dialect MF --unspecified UAR012=unguaranteed ROOT.cbl` shows `     1.4142` with the warning, and so does `cobaltite run --project . ROOT.cbl` with this `cobaltite.toml`:

```toml
[source]
dialect = "mf"

[unspecified]
rules = { UAR012 = "unguaranteed" }
```

This one is refused at the default, and also with `--unspecified UAR012=unguaranteed` and `UAR012=measured`, with `not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SINE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SIN(1)
           DISPLAY SHOWN
           GOBACK.
```

In the text, `COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` in `PIC 9V9(4)` shows `01000` (0.1000; 39 threes).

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

## Programs of IBM, ISO 1985, RM/COBOL and GnuCOBOL

**Programs of IBM, ISO 1985 and RM/COBOL with an operand which their manual forbids are refused before they run: nothing is shown or written.** `check` reports each place as an error. GnuCOBOL takes all of these forms, as cobc 3.2 does.

| Form | Result before | What to write | IBM | ISO 1985 | RM/COBOL 12 |
| --- | --- | --- | --- | --- | --- |
| `POINTER` of `STRING` with too few digits for the size of the target and 1 more | it ran, and stopped where the position did not fit | an item with enough digits | SC27-8713-03, p. 458 | X3.23-1985, VI-131 | PDF p. 441 |
| the same of `UNSTRING` | the same | the same | p. 466 | VI-136 | not an error |
| `DELIMITER IN` or `COUNT IN` of an `UNSTRING` without `DELIMITED BY` | the count was the size of the receiver | leave it out, or add `DELIMITED BY` | p. 467 | VI-136 | PDF p. 448 |
| `REVERSE`, `UPPER-CASE`, `LOWER-CASE` or `TRIM` of a number | its digits were taken as characters | an alphanumeric item which redefines it | pp. 627, 663, 589, 657 | X3.23a-1989, A-67, A-51 | has no functions |
| `STRING ... INTO A(2:3)`, `UNSTRING A(1:4)` | the part was used | an elementary item of that part, in a group which redefines the item | not an error | VI-131, VI-136 | PDF pp. 441, 448 |

This program is refused; before, it showed `AB12044321` for IBM and ISO 1985:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT)
           STOP RUN.
```

The messages for IBM; those for ISO 1985 name its pages:

```text
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (SC27-8713-03, p. 467)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (SC27-8713-03, p. 466)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (SC27-8713-03, p. 627)
```

This one is accepted and shows the same:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE 4 TO CNT
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT-X)
           STOP RUN.
```

It shows:

```text
AB12044321
```

### A position with decimals

What `A(N:1)` or `A(1:N)` does where `N` has decimals depends on the dialect:

| Dialect | Rule | `N` is 2.6 |
| --- | --- | --- |
| IBM | cut in fixed point, rounded in floating point (SC27-8714-03, p. 110); one in floating point which ends in exactly .5 stops the run, point `UAR023` | 2; 3 in floating point |
| ISO 1985 | the run stops there, as it has to be an integer (X3.23-1985, IV-23) | stops |
| RM/COBOL | the run stops there, point `UAR024` (Language Reference 12, PDF p. 199) | stops |
| GnuCOBOL | each operand and each quotient is cut, as cobc 3.2 does | 2 |

- **An expression with ISO 1985** is judged by its whole value. With `K PIC 9 VALUE 5`, `A(K / 2 * 2:1)` is `A(5:1)`, as before. `A(K / 2:1)` stops with `a start or length of reference modification is 2.5`, and `A(K / 3 * 3:1)` with `4.99999999999999`, as a third has no last digit. Both stopped before too, with another message. Compute such a position into an integer item, or use `FUNCTION INTEGER`.
- **Another result with GnuCOBOL:** a position which is computed from numbers with decimals, or with a division. With `W` 1.5, `A(W + W:1)` is `A(2:1)`; before it was `A(3:1)`. The same for integers whose quotient has decimals: with `K` 5, `A(K / 2 * 2:1)` is `A(4:1)`; before it was `A(5:1)`. Compute the position into an integer item first if you want the sum.
- **Refused with GnuCOBOL before the run:** a literal with decimals in a position, as `A(1.5:1)`, and an item with decimals which is not of `USAGE DISPLAY`. cobc 3.2 takes their digits without the point and reads outside the item. Programs with them ran before where the computed position was an integer in the item: with `K` 5, `A(K * 0.6:1)` was `A(3:1)`.
- **To be right in every dialect,** cut or round it yourself: `COMPUTE POS ROUNDED = N`, with `POS` an integer item.
- Before, such a position stopped the run in most programs with a message such as `A(0:1) is not within its 6 characters`.

### What runs now

- **`UNSTRING`** takes apart a function which gives characters, as `UNSTRING FUNCTION UPPER-CASE(S)`, for IBM, ISO 1985 and GnuCOBOL. GnuCOBOL also takes a literal there, and puts a piece into a number of any `USAGE` and into an edited item. A piece with other characters than digits stops the run where the item is in floating point.
- **`NUMVAL`, `NUMVAL-C` and `NUMVAL-F`** run with `DECIMAL-POINT IS COMMA`: `NUMVAL("1,5")` is 1,5 for IBM, ISO 1985 and GnuCOBOL (`NUMVAL-F` not for ISO 1985). `NUMVAL("1.5")` stops the run for IBM and ISO 1985, and is 15 for GnuCOBOL, which passes over the point.
- **`STRING`** of GnuCOBOL puts its characters into edited and `JUSTIFIED` items as they are; that of RM/COBOL takes a number of `USAGE DISPLAY` as its target.
- Not yet in Java: `UNSTRING` into an item in floating point, `STRING` into an edited or `JUSTIFIED` item, and the functions `TEST-NUMVAL`, `TEST-NUMVAL-C` and `TEST-NUMVAL-F`.
