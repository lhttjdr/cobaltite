# When a MOVE or a comparison of a number stops the program (Micro Focus)

What to change or set when a program stops because the value of a binary item has more digits than its picture, when it is refused for [an index in a MOVE](#move-of-an-index), or when [a text literal](#a-text-literal-moved-to-a-number) or [an edited item](#a-numeric-edited-item-moved-to-a-number) gives zero as a number.

Related: [semantic rules](../execution/semantic-rules.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

A program which ran, or stopped, with an older version can do something else now: see [older versions and now](#older-versions-and-now).

**With a binary item the program stops at the statement, during the run: what it showed and wrote before stays.** `run`, a compiled program and Java do the same. The best remedy is [a MOVE to a DISPLAY item first](#keep-all-digits), which keeps all digits.

## Which programs stop

A binary item stops the program when both hold:

- Its value has more digits than its picture has 9s. The bytes of `PIC 9(4) COMP-5` hold up to 65535, for example.
- It is moved to characters (an alphanumeric item, a group) or compared with them.

These items can have such a value:

- `COMP-5` and `COMP-X` with a picture of 9s;
- `COMP`, `BINARY` and `COMP-4` with the directive `NOTRUNC`;
- the same with the default `TRUNC`, when their bytes were filled without a `MOVE` to the item itself: through a group, a `REDEFINES` or a record which was read;
- `PIC X(16) COMP-X` and `COMP-5` with more than 38 digits.

`DISPLAY`, arithmetic, a comparison with a number and a `MOVE` to a number are not affected.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

with the message:

```text
not supported: moving a binary item with the value 65535 to characters, or comparing it with them, as its picture or its type has 4 digits and no page tells what becomes of the others
```

No page of Micro Focus tells which digits the characters get, so it is the point [UAR013](../unspecified-behaviour.md#registered-points).

## Keep all digits

Move the item to a `DISPLAY` item with enough 9s first, and that one to the characters. This shows `65535`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-D PIC 9(5).
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-D
           MOVE CODE-D TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

For a comparison, compare the `DISPLAY` item, or compare with a number.

## Take the last digits

To run the program as it is, accept the point. The characters then get the last digits, as many as the picture has: `5535` here. The first digits are lost, a warning tells it, and Micro Focus is not guaranteed to do the same.

```sh
cobaltite run --dialect MF --unspecified UAR013=unguaranteed CODES.cbl
```

In a project, `cobaltite.toml` has it, and `cobaltite run --project . CODES.cbl` reads it:

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR013 = "unguaranteed" }
```

## MOVE of an index

**An index-name or a `USAGE INDEX` item is no operand of `MOVE`, neither sending nor receiving. The program is refused before it runs.** This one is:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           MOVE I TO N
           DISPLAY N
           GOBACK.
```

with the message:

```text
I is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)
```

Write `SET` with the receiving item first. This shows `002`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           SET N TO I
           DISPLAY N
           GOBACK.
```

- To keep an index in a `USAGE INDEX` item: `SET KEPT TO I`, and back `SET I TO KEPT`.
- A `MOVE` of a group in which there is a `USAGE INDEX` item is not affected.

## A text literal moved to a number

**A literal which is no integer gives zero, with a warning, and the program goes on.** A text is moved to a number as an unsigned integer, so a point is no decimal point. This shows `00`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC 9V9.
       PROCEDURE DIVISION.
           MOVE "1.5" TO R
           DISPLAY R
           GOBACK.
```

with the warning:

```text
warning: "1.5" does not represent an integer, so zero is moved to R (HRLHLHPDFA02)
```

- Write the number without quotes: `MOVE 1.5 TO R`.
- `check` reports it as an error, with the id `check.moves.not-integer`. It looks at `MOVE` only: for `INITIALIZE … REPLACING` only `run`, `compile` and `java` give the warning.
- With the directive `RM` the characters are moved as they are, so there is neither a warning nor a refusal.
- Of a text with more than 38 characters the last 38 count.

### Digits with a sign or with spaces

**`"-5"` and `" 12"` are refused before the program runs, also where the statement is never reached**, as no page tells whether they represent an integer ([UAR014](../unspecified-behaviour.md#registered-points)). No level accepts them. This program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LEVELS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(3).
       PROCEDURE DIVISION.
           MOVE "-5" TO N
           IF N = -5 DISPLAY "MINUS FIVE" END-IF
           GOBACK.
```

with the message:

```text
not supported: moving "-5" to N, as no page tells whether digits with a sign or with spaces represent an integer (HRLHLHPDFA02)
```

Write the number: `MOVE -5 TO N`.

### ALL with a literal

**`MOVE ALL "12"` to a number repeats the text to the size of the item.** For a number which is not of `USAGE DISPLAY` or `NATIONAL`, as `COMP-3`, no page tells that size, so it is refused where the result depends on it ([UAR015](../unspecified-behaviour.md#registered-points)); `ALL "0"` is always zero. This program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3) COMP-3.
       01 D PIC 9(3).
       PROCEDURE DIVISION.
           MOVE ALL "12" TO N
           MOVE N TO D
           DISPLAY D
           GOBACK.
```

with the message:

```text
not supported: MOVE ALL to N, as no page tells how many character positions a number has which is not of USAGE DISPLAY or NATIONAL (HRLHLHCLANU014F004)
```

Write the number: `MOVE 121 TO N`.

## A numeric-edited item moved to a number

If the characters in the item do not fit its picture, as after a `MOVE` to the group which it is in, the number is zero (HRLHLHPDFA02), and nothing is told. This shows `000`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 E PIC ZZ9.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE "N/A" TO G
           MOVE E TO N
           DISPLAY N
           GOBACK.
```

If the program needs to know it, test the characters before the `MOVE`.

With `$SET DE-EDIT"1"` the digits are taken as they stand, without the picture, and any other character, also a leading space, stops the run or refuses the program: `UDI033`, which no level accepts, as no page tells the number (HRCDRHCDIR2K). The same holds for an item with `FROM` or `USING` in the `SCREEN SECTION`, and `ACCEPT` of an edited item of the screen into a number is refused. Leave the directive out for such a `MOVE`, or write `$SET DE-EDIT"2"` before it and `$SET DE-EDIT"1"` after it.

## A condition-name of a numeric-edited item

**A number as the value of a level 88 is edited, for `SET` and for `IF` alike** (HRLHLHPDF40R). This shows `[  7]`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC ZZ9.
          88 IS-SEVEN VALUE 7.
       PROCEDURE DIVISION.
           SET IS-SEVEN TO TRUE
           IF IS-SEVEN DISPLAY "[" E "]" END-IF
           GOBACK.
```

- A text as the value is taken as it is: `VALUE "7"` puts `7` and two spaces into the item.
- A number with a sign is refused before the run, as only a signed numeric item can have one.

## Older versions and now

| In the program | Older versions | Now |
| --- | --- | --- |
| `MOVE` from or to an index-name or a `USAGE INDEX` item | ran, and moved the occurrence number | refused before the run: write [`SET`](#move-of-an-index) |
| `MOVE "-5" TO N`, also `" 12"` and `"12 "` | stopped at the statement with "this is not a valid number"; ran if the statement was never reached | [refused before the run](#digits-with-a-sign-or-with-spaces) (UAR014): write the number without quotes |
| `MOVE "1.5" TO R` | stopped at the statement with the same message | [zero, with a warning](#a-text-literal-moved-to-a-number), and the program goes on; `check` reports an error and ends with 1 |
| an edited item with characters such as `N/A`, moved to a number | stopped with error 163 (COBRT163) | [zero, and nothing is told](#a-numeric-edited-item-moved-to-a-number): test the characters before the `MOVE` if the program relied on the stop |
| a text of more than 31 characters, moved to a number | the last 31 characters counted | the last 38 characters count |
