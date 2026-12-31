# When a MOVE of COMP-1 or COMP-2 gives 8.6 for 8.7 (Micro Focus)

Why a `MOVE` of a floating-point item to a number can give a last digit which is one too small, and what to write instead.

Related: [numbers](numbers.md) · [semantic rules](../execution/semantic-rules.md) · [all docs](../README.md)

**The `MOVE` cuts the binary number which the item holds, and does not round.** Micro Focus tells the same of its own programs: "COBOL does not round numbers by default", and 2.3 through a `COMP-2` item is shown as 2.29 ("Avoiding Data Inaccuracies", [evidence](../evidence/micro-focus.md#mf-move-floating)). There is no message. `run`, a compiled program and Java do the same.

## Which results are too small

Most decimal numbers have no exact binary form. A `COMP-1` item with 8.7 holds 8.69999980926513671875, so this shows `8.6`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

- About four of ten numbers with one or two decimals are affected, if the receiver has as many decimals as the number.
- Numbers which are exact are not affected: 12.5, 0.25 and integers.
- `INITIALIZE … REPLACING`, `MOVE CORRESPONDING`, `READ … INTO` and `WRITE … FROM` cut as the `MOVE` which they are.
- With `--dialect IBM` the number is rounded, and with `--dialect GC` it is cut.

## Keep the number in decimal

This is the best remedy for amounts. An item with a decimal picture holds 8.7 itself, and this shows `8.7`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC S9(7)V99 COMP-3.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

## Round the number

If the item has to stay `COMP-1` or `COMP-2`, use `COMPUTE` with `ROUNDED`. A `COMPUTE` without `ROUNDED` cuts as the `MOVE` does. This shows `8.7`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE
           DISPLAY SHOWN
           GOBACK.
```

This needs no setting, as the item is the whole expression.

## Calculate with the item

Any other arithmetic which uses the value of a floating-point item, and a comparison with one, is the point [UAR001](../unspecified-behaviour.md#registered-points): no page tells how many digits of the item take part, so it is refused by default. This program shows `17.4` with the setting below:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 99.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE * 2
           DISPLAY SHOWN
           GOBACK.
```

The setting in the command:

```sh
cobaltite run --dialect MF --unspecified UAR001=unguaranteed PRICE.cbl
```

In a project, `cobaltite.toml` has it, and `cobaltite run --project . PRICE.cbl` reads it:

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR001 = "unguaranteed" }
```

## What the item holds

`MOVE`, `VALUE`, `INITIALIZE` and a column of a database store the nearest binary number in a `COMP-1` or `COMP-2` item, which can be a little above or below the decimal one. A `COMP-2` item with 1.1 holds 1.100000000000000088…, is shown as ` .110000000000000009E 01`, and gives 1.1 to `PIC 9V9`.

## Results of earlier builds and now

An earlier build of Cobaltite stored the next binary number which is not further from zero. So with `--dialect MF` a program gives another result if it stores a decimal number whose nearest binary number is above it, as 1.1 or 0.1, in a `COMP-1` or `COMP-2` item. Compiled programs and Java do the same.

| Program | Earlier | Now |
| --- | --- | --- |
| `MOVE 1.1 TO D` and `MOVE D TO N`, where `D` is `COMP-2` and `N` is `PIC 9.9` | `1.0` | `1.1` |
| `MOVE 1.1 TO D` and `DISPLAY D` | ` .109999999999999987E 01` | ` .110000000000000009E 01` |
| `MOVE 1.1 TO F` and `DISPLAY F`, where `F` is `COMP-1` | ` .10999999E 01` | ` .11000000E 01` |
| `COMPUTE N = D` and `COMPUTE N ROUNDED = D`, where `D` is `COMP-1` or `COMP-2` | refused (`UAR001`) | run |
| `IF D > 0.1` after `MOVE 0.1 TO D`, with `UAR001=unguaranteed` | false | true |

Exact numbers, and numbers whose nearest binary number is below them, as 8.7, have the same result as before. There is no setting for the earlier result; [keep the number in decimal](#keep-the-number-in-decimal) where the last digit counts.

## External floating-point items

Micro Focus has data items with an external exponent, such as `PIC +9.9(3)E+99` or `PIC -9.9(3)E-99`: their bytes are a sign, a significand, `E`, the sign of the exponent and two digits (HRLHLHPDF40G). `run`, a compiled program and Java take them with Micro Focus rules: their size, a text literal of their external form as `VALUE` (HRLHLHPDF40R), an exact `MOVE` to and from numbers, numeric-edited items, `COMP-1`, `COMP-2` and other external floating-point items, group moves as characters, `DISPLAY` of the stored bytes, reference modification as an alphanumeric item (HRLHLHCLANU045F005), and `CALL` `BY REFERENCE` and `BY CONTENT`.

This shows `+1.250E+01` and `00012500`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 SHOWN PIC 9(5)V9(3).
       PROCEDURE DIVISION.
           MOVE 12.5 TO RATE
           DISPLAY RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

### JUSTIFIED is refused

HRLHLHPDF40G and HRLHLHPDF40B forbid `JUSTIFIED` on an external floating-point item, so it is refused before the run with `RATE cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out`. Leave the clause out: `JUSTIFIED` has no effect on an external floating-point item (HRLHLHPDF40G). IBM and GnuCOBOL programs keep their message that the picture is not supported.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 JUSTIFIED.
       PROCEDURE DIVISION.
           DISPLAY "X"
           GOBACK.
```

### What is refused as not yet

The programs below stop with the same words and exit status in `run`, a compiled program and Java (1 before the run, 3 at a `MOVE`). A message which begins with `not yet:` means that no Micro Focus page tells the result; a rule of a page (`JUSTIFIED`, a class condition, `DIVIDE` with `REMAINDER`) keeps that page's wording without `not yet:`.

- `VALUE` other than a text literal of the external form, such as a numeric literal, `ZERO`, `SPACES` or text which is not the form of the picture. This program stops with `not yet: the VALUE of RATE is not yet a text literal of its external form (HRLHLHPDF40R)`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 VALUE 12.5.
       PROCEDURE DIVISION.
           DISPLAY RATE
           GOBACK.
```

- An elementary `MOVE` between alphanumeric or alphanumeric-edited data and an external floating-point item, in either direction (HRLHLHPDFA02). Moving to the item stops with `not yet: this MOVE to RATE, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)`, and moving from it with `not yet: this MOVE from RATE, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)`. A group move, and text moved to an item which redefines it, move the bytes:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE TEXT TO RATE
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE RATE TO TEXT
           GOBACK.
```

- Zero: no page tells its digits or its sign. This program stops with `not yet: MOVE of zero to the external floating-point item RATE: no page tells the digits or the sign of zero`, and bytes which are all zero stop with `not yet: MOVE from the external floating-point item RATE, which is zero: no page tells the value or the sign of zero`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 0 TO RATE
           GOBACK.
```

- A last digit which would be cut or rounded: a value with more digits than the picture, or a binary value whose first digit left out is 5 or more. This program stops with `not yet: MOVE of 1.2345 to RATE, which has 4 digit positions: the last digit would be cut or rounded, and no page tells which`. A value whose first digit left out is 0 to 4 runs, as 1.2341 to 4 digits:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 1.2345 TO RATE
           GOBACK.
```

- A value whose `COMP-1` and `COMP-2` readings give different digits: HRLHLHPDFA02 converts through "its equivalent internal floating-point value", and no page tells which of the two it is. This program stops with `not yet: MOVE of a value to RATE, whose picture +9(15)V9E-99 has 16 digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9(15)V9E-99.
       PROCEDURE DIVISION.
           MOVE 0.1 TO RATE
           GOBACK.
```

- An exponent outside ±99, overflow or underflow of `COMP-1` or `COMP-2`. This program stops with `not yet: MOVE of a value to RATE: the exponent must be a PIC 99 (HRLHLHPDF40G)`; overflow stops with `overflow (COMP-1)` and underflow with `underflow (COMP-1)`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC -.9(4)E-99.
       01 SOURCE PIC +9.9(3)E+99.
       01 SOURCE-X REDEFINES SOURCE PIC X(10).
       PROCEDURE DIVISION.
           MOVE "+1.000E+99" TO SOURCE-X
           MOVE SOURCE TO RATE
           GOBACK.
```

- Bytes which are not the form of the picture: a sign, digit, point, `E`, exponent sign or exponent digit which does not fit. This program stops with `not yet: MOVE from the external floating-point item RATE, whose bytes +1.2A0E+02 are not those of its picture +9.9(3)E+99: RATE has 'A' in a digit position`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 RATE-X REDEFINES RATE PIC X(10).
       01 NUMBER PIC 9(4).
       PROCEDURE DIVISION.
           MOVE "+1.2A0E+02" TO RATE-X
           MOVE RATE TO NUMBER
           GOBACK.
```

- Arithmetic (`ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE` and `COMPUTE`, and `PERFORM VARYING`), comparisons, `EVALUATE`, testing a level 88, `INITIALIZE`, `INSPECT`, `SORT` or `MERGE` keys, `ACCEPT`, `STRING`, `UNSTRING`, `SEARCH`, `CALL BY VALUE`, intrinsic functions, JSON and XML, `EXEC SQL` host variables, screen and report items. The pages allow floating-point items as numeric operands and tell no precision, so this program stops with `not yet: ADD with the external floating-point item RATE: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float (slice 2)`; `DIVIDE` with `REMAINDER` is refused by HRLHLHPDF80E:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           GOBACK.
```

- A class condition: HRLHLHPDF60H forbids it for external floating-point items. This program is refused with `RATE cannot be used in a class condition, as class conditions cannot be used for external floating-point items`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           IF RATE IS NUMERIC DISPLAY "Y" END-IF
           GOBACK.
```

Statements outside arithmetic which take a number, such as `PERFORM RATE TIMES`, `GO TO ... DEPENDING ON RATE`, `SET RATE UP BY 1`, `SET ... UP BY RATE`, `WRITE ... ADVANCING RATE`, a pointer `UP BY RATE`, `ALLOCATE` with `RATE` as its size and `LINAGE IS RATE LINES`, are refused before the run with `not supported: RATE has the picture +9.9(3)E+99`. For Micro Focus, an external floating-point item with an actual decimal point in a program with `DECIMAL-POINT IS COMMA` is refused before the run with `not yet: RATE is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)`; an item with an assumed point (`V`) runs. IBM and GnuCOBOL keep their refusal of the picture.

`check` and `lint` keep treating the item as floating point until the next slice; `check --for run,compile,java` reports these refusals. IBM and GnuCOBOL keep the message that the picture is not supported.
