# When a MOVE or a comparison of a number stops the program (Micro Focus)

What to change or set when a program stops because the value of a binary item has more digits than its picture, when it is refused for [an index in a MOVE](#move-of-an-index), or when [a text literal](#a-text-literal-moved-to-a-number) or [an edited item](#a-numeric-edited-item-moved-to-a-number) gives zero as a number; which other numbers of Micro Focus stop a program, and which [show a minus sign with zero](#zero-with-a-minus-sign).

Two sections are for other dialects too: [an unused half byte which is not zero](#an-unused-half-byte-which-is-not-zero) in a `COMP-3` or `COMP-6` item, and [`BLANK WHEN ZERO` with a sign or a `USAGE`](#blank-when-zero-with-a-sign-or-a-usage).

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
- `check` reports it as an error, with the id `check.moves.not-integer`. It looks at `MOVE` and at `INITIALIZE … REPLACING`.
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
| a `PICTURE` clause of a group, as `01 A PIC X(3).` with `02 B PIC X.` after it | ran, and the picture was left out: `A` had the length of `B` | refused before the run, for every dialect: `A cannot have a PICTURE clause, as it has items in it`. Take the clause away, or give the items below it another level |
| `BLANK WHEN ZERO` of a picture with `*`, as `PIC **9`, with a release up to level 11 (`--dialect MF:SX-2.2`, `MF:NE-3.1`, `MF:OC-4.1`) | ran, and the item was blank when it was zero | refused before the run, as `NOBWZSTAR` is the default of these releases: `BLANK WHEN ZERO cannot be given for the picture **9, which has *`. Give `BWZSTAR` (level 11), or take the clause away. In Object COBOL 4.1 and older `BWZSTAR` is refused too, as it needs `EARLY-RELEASE` |
| `BLANK WHEN ZERO` of a number with `S` (also `SIGN SEPARATE`), of a `USAGE` which is not `DISPLAY`, of a picture such as `X(3)` (also by `VALUE "ABC"` without `PICTURE`), and of a group, but not one of the Screen Section of Micro Focus; in data items, reports and screens | crashed when a value was stored in a number with `S`, or in most binary and packed ones; with `SIGN SEPARATE` 5 and -5 both showed `S05`. Ran where nothing was stored, and for `COMP-1`, `INDEX`, `POINTER`, `X(3)` and groups, where the clause did nothing, and for short `COMP` items of IBM and RM/COBOL. `cobaltite java` did not crash: `S99` showed `S05`, one character too long, and the classes of a program with `PIC 99 COMP` were refused by `javac` | [refused before the run](#blank-when-zero-with-a-sign-or-a-usage), for every dialect |
| `PIC SZZ9`, `S9,999`, `S99CR`, `SX(3)`: `S` with other symbols than `9`, `V` and `P` | crashed at the first value, or ran where nothing was stored | [refused before the run](#blank-when-zero-with-a-sign-or-a-usage), for every dialect |
| `cobaltite java`: `DIVIDE A BY Z GIVING R ON SIZE ERROR …`, where Z is zero and the characters of A are no number, with the dialects of Micro Focus and IBM | the phrase `ON SIZE ERROR` was carried out | the program stops, as with `run` and compiled: A is read first (error 163 with Micro Focus). Test A with `IF A NUMERIC` before the `DIVIDE` if it can have other characters |

## Zero with a minus sign

A negative number which is cut to zero keeps its sign: "It is possible, therefore, for the numeric value to be zero but for the sign to be negative" (HRLHLHDPF60RS005). `MOVE`, `COMPUTE` and the other arithmetic statements do so, for items of `DISPLAY` and `COMP-3` with a sign, and for edited items with `+`, `-`, `CR` or `DB`.

Who is affected: programs that store a number between -1 and 0 in an item without decimals, or a small negative amount in one with fewer decimals.

| What is done | Older versions | Now |
| --- | --- | --- |
| `-0.04` stored in `PIC ---9` | `   0` | `  -0` |
| `-0.04` stored in `PIC 9.9CR` | `0.0  ` | `0.0CR` |
| `-0.04` stored in `PIC S9`, shown with `DISPLAY` | `0+` | `0-` |
| the bytes of `-0.04` in `PIC S9 COMP-3` | `X"0C"` | `X"0D"` |

Such a zero is equal to zero in a comparison, and a `MOVE` to another number with a sign takes the sign along. A `MOVE` of it to an edited item that shows signs stops the program, as no page tells whether it counts as negative there ([UAR022](../unspecified-behaviour.md#registered-points)). This program shows `  -0` and stops at the second `MOVE` to `SHOWN`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

with the message:

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

To have zero without a sign, compute with the item first: the result of `ADD 0` is zero, which is not negative. This shows `  -0` and `   0`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           ADD 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

`--unspecified UAR022=unguaranteed` does the same without a change of the program, with a warning.

A number can have such a zero from the `VALUE` of its group too, as `000p` in a `PIC S9(4)`. Java lost its sign there and has it now, as `run`: [translate such programs again](other-results.md#the-first-value-of-a-group-in-java).

## Other numbers which stop or are refused

| What the program has | Older versions | Now | What to do |
| --- | --- | --- | --- |
| `MOVE` of `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` or `BINARY-DOUBLE` to characters or a group | the last 2, 4, 9 or 18 digits without the sign: -12 of a `BINARY-LONG` gave `000000012`, 2147483647 gave `147483647`. To a group: its bytes | refused before the run, as the receiver has to be numeric or numeric-edited (HRLHLHPDFA02) | `MOVE` to an edited item first, as below |
| `MOVE` of `PIC X(8) COMP-X` or `COMP-5` to characters, or a comparison with them, from 4.0 on | ran with 18 digits, and the `MOVE` of still older ones with 20 | refused before the run: 18 or 19 digits ([UAR021](../unspecified-behaviour.md#registered-points)); with `unguaranteed` 18 | `MOVE` to a `DISPLAY` item with 20 digits first |
| `COMP-3` with an even number of digits whose first half byte is not zero, as `X"12345F"` in a `PIC 9(4)` | `run` had 12345, and Java stopped | the program stops where it reads the number ([UAR020](../unspecified-behaviour.md#registered-points)); with `unguaranteed` it is 2345 | correct the data, or describe the item with one more digit |
| The same for IBM and ISO 1985, and for RM/COBOL also `COMP-6` with an odd number of digits | `run` had 12345; Java stopped for IBM and ISO 1985, and does not translate RM/COBOL with the signs of the dialect; `COMP-6` gave its digits without a word | the program stops where it reads the number, and for IBM and ISO 1985 also where it tests it for `NUMERIC` ([UAR027](../unspecified-behaviour.md#registered-points)); with `unguaranteed` it is 2345 | correct the data, or describe the item with one more digit, [as below](#an-unused-half-byte-which-is-not-zero) |
| The same for GnuCOBOL, as in the example below | `run` had 12345 and set the half byte to zero in an `ADD`; Java stopped | 2345, as cobc 3.2 has it. `ADD` and `SUBTRACT` past the picture leave the digit in the half byte, and `MOVE` to a longer `COMP-3` takes it along | for a sum which can be too large: `ON SIZE ERROR`, or an item with one more digit |
| The same for GnuCOBOL in a comparison of two packed items | `run` compared 12345, and for `COMP-6` the digits of the picture; Java stopped | 2345 is compared, as in cobc 3.2. With decimals, `P`, more than 18 digits or two `COMP-6` items of the same odd number of digits the program stops at the comparison, as cobc 3.2 does it differently there | compare with a `DISPLAY` item, [as below](#with-gnucobol) |
| The same for GnuCOBOL in a key of `SORT` or `MERGE` | the half byte counted in `COMP-3`, but not after an `ADD` past the picture, and not in `COMP-6`; with `A` to `F` the program stopped | it counts as one more digit of the key, 10 to 15 for `A` to `F`, as in cobc 3.2: 9999 plus 1 comes after 9999 | for another order, take a key with one more digit, or a `DISPLAY` item |
| The same for GnuCOBOL with `P` at the end of the `PICTURE`, as `9(4)P`, in an `ADD` or `SUBTRACT` of one number or the step of `PERFORM VARYING`, also where a sum past the picture has `ON SIZE ERROR` | `run` counted with the half byte or set it to zero, or found a size error | the run stops at the statement: `not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE …`, as cobc 3.2 does it differently for each amount | correct the data, use `COMPUTE` instead of `ADD` or `SUBTRACT`, or describe the item without `P` |
| `COMP-6` of Micro Focus with an odd number of digits and a half byte which is not zero | gave its digits without a word | the program stops where it reads the number or tests it for `NUMERIC` ([UAR020](../unspecified-behaviour.md#registered-points)) | correct the data, [as below](#an-unused-half-byte-which-is-not-zero) |
| A `COMP-1` or `COMP-2` item as an exponent, as `4 ** F`, with `UAR001=unguaranteed` | the exponent was taken without its decimal point: 1.5 as 15 | refused before the run, as the item may not hold an integer ([UAR004](../unspecified-behaviour.md#registered-points)); no level accepts it | where it holds an integer, `MOVE` it to an item such as `PIC 9(4)` first and use that as the exponent: with 2, `4 ** E` is 16 |

**The first item has to be large enough, or digits or the sign are lost without a word:**

- `BINARY-CHAR` has up to 3 digits, `BINARY-SHORT` 5, `BINARY-LONG` 10 and `BINARY-DOUBLE` 20. A `PIC X(8)` item has up to 20.
- An edited item with `-` keeps the sign. A `DISPLAY` item with a sign loses it when it is moved to characters.

This program shows `-2147483647` and `00000000000000000012`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIGITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNT-L BINARY-LONG VALUE -2147483647.
       01 COUNT-X PIC X(8) COMP-X VALUE 12.
       01 COUNT-E PIC -(10)9.
       01 COUNT-D PIC 9(20).
       01 TEXT-X PIC X(20).
       PROCEDURE DIVISION.
           MOVE COUNT-L TO COUNT-E
           MOVE COUNT-E TO TEXT-X
           DISPLAY TEXT-X
           MOVE COUNT-X TO COUNT-D
           MOVE COUNT-D TO TEXT-X
           DISPLAY TEXT-X
           GOBACK.
```

## An unused half byte which is not zero

**A `COMP-3` item with an even number of digits has a half byte at the front which no digit uses, and so has a `COMP-6` item with an odd number.** Where it is not zero, no page of IBM, Micro Focus, RM/COBOL or ISO 1985 tells which number the item has. The program stops where it reads the number: in a `MOVE` of the item, arithmetic, a comparison, a key of `SORT`. A `MOVE` of its group or of the record goes on.

This program stops with the rules of IBM:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC.
          05 AMOUNT PIC 9(4) COMP-3.
       01 SHOWN PIC 9(5).
       PROCEDURE DIVISION.
           MOVE X"12345F" TO REC
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

with the message:

```text
not supported: reading a COMP-3 item whose first half byte, which none of its digits uses, is 1 and not zero (Enterprise COBOL 6.5 Programming Guide, PDF pp. 451 and 464; RM/COBOL 12 Language Reference, COMPUTATIONAL-3 Usage and COMPUTATIONAL-6 Usage; ANSI X3.23-1985, VI-47)
```

- **The digit belongs to the number:** describe the item with one more digit. The storage stays the same. This shows `12345`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC.
          05 AMOUNT PIC 9(5) COMP-3.
       01 SHOWN PIC 9(5).
       PROCEDURE DIVISION.
           MOVE X"12345F" TO REC
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

- **The digit is garbage:** correct the data, or take the digits of the picture with `--unspecified UAR027=unguaranteed`. The first program then shows `02345`, with a warning.
- **Micro Focus:** the same, with `UAR020` instead of `UAR027`. Also `COMP-6` with an odd number of digits stops there, as `X"1234"` in a `PIC 9(3) COMP-6`, where it is read and where it is tested for `NUMERIC`.

### With GnuCOBOL

**A sum past the picture stays in the half byte:** the item shows 0000, and the longer item gets 10000 (NUM-620).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) COMP-3 VALUE 9999.
       01 P PIC 9(5) COMP-3.
       PROCEDURE DIVISION.
           ADD 1 TO N
           MOVE N TO P
           DISPLAY N "/" P
           GOBACK.
```

**A comparison of two packed items without decimals and of up to 18 digits leaves the half byte out**, so that a counter can go past its picture and be compared (NUM-650, NUM-653 to NUM-655, NUM-674).

It stops where one of the items has a digit there, and one of these holds (NUM-651, NUM-652, NUM-670 to NUM-673, NUM-675, NUM-676):

- one of them has decimals or `P` in its `PICTURE`, as `N` and a `PIC 9(5)V99 COMP-3`;
- one of them has more than 18 digits;
- both are `COMP-6` with the same odd number of digits;
- a packed item is compared with `FUNCTION ABS`, `MAX`, `MIN`, `MEAN` or `MEDIAN` of a packed item. With the subscript `ALL` of a table whose items have such a half byte, as in `FUNCTION MAX(T(ALL))`, it is refused before the run, whatever is in it (NUM-678, 680 to 685): `MOVE` the result to a `DISPLAY` item first.

The message:

```text
not supported: a comparison of two packed numbers (COMP-3 or COMP-6), of which one has a digit in its unused half byte: whether cobc 3.2 counts it depends on the descriptions of both
```

`MOVE` one of them to a `DISPLAY` item first and compare with that: cobc 3.2 then leaves the half byte out (NUM-656, NUM-677). An expression such as `P * 1` is no remedy, as cobc 3.2 takes it as `P`.

**With `P` at the end of the `PICTURE`**, as in `PIC 9(4)P COMP-3`, an `ADD` or `SUBTRACT` of one number stops, with `CORRESPONDING` too, and so does the step of `PERFORM VARYING` (NUM-645 to NUM-649, NUM-692 to NUM-694):

```text
not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE, whose unused half byte has or gets a digit: cobc 3.2 counts it for some amounts and not for others
```

- **`ADD` or `SUBTRACT`:** use `COMPUTE`, which leaves the half byte out (NUM-695), or describe the item without `P`.
- **`PERFORM VARYING`:** correct the data, so that the half byte is zero, or take an item without `P`.

## BLANK WHEN ZERO with a sign or a USAGE

**`BLANK WHEN ZERO` is only for a number without `S` which is `DISPLAY`, and for a numeric-edited item without `*`** (HRLHLHPDF404, HRLHLHPDF40Q). Micro Focus takes `*` with `BWZSTAR`; with the other dialects a program with `*` is not refused yet. Everything else is refused before the run, in every dialect. This program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE -12 TO AMOUNT
           DISPLAY AMOUNT
           GOBACK.
```

with the message

```text
AMOUNT cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO
```

Take the clause away from the number, and show the number through an item with an edited picture:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP VALUE -12.
       01 SHOWN PIC -(4)9 BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           MOVE 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           GOBACK.
```

It shows `[  -12]` and `[     ]`.

- `-(4)9` and `-9(4)` show the sign and are one byte longer than `S9(4)`: if the item is in a record, its layout changes. A number which is never negative needs only `S` taken away.
- In a `COMP` group give the item `USAGE DISPLAY`.
- Of a group, also of a report or a screen, give the clause to each number in it. A group of the Screen Section of Micro Focus can have it: there it [counts for the numbers in the group](other-results.md#clauses-of-a-group-on-the-screen).
- `COMP-1` and `COMP-2`: move the item to one with an edited picture, such as `ZZ9.99 BLANK WHEN ZERO`.
- `INDEX`: `SET N TO X`, then move the number `N` to the edited item. `POINTER`: leave the clause out, as there is no number to show.
- A picture such as `X(3)`, or `VALUE "ABC"` without `PICTURE`: leave the clause out, or write the picture of a number, such as `ZZ9`.
- GnuCOBOL: a screen item which shows a number with `FROM` or `USING` and has no `PICTURE`: write the picture of the number.
- `PIC SZZ9` is refused also without the clause: write `-ZZ9` or `+ZZ9`.
- `ISO:1985`: the message for `S` names [`UDT072`](../unspecified-behaviour.md#registered-points), as the standard of 1985 does not tell whether it is allowed. No level of `--unspecified` accepts it.
- RM/COBOL: the compile option S, with which the sign is a trailing `+`, is not supported yet; write `9(4)+`.

## CORRESPONDING with BINARY-LONG and PIC X(n) COMP-X

**`ADD` and `SUBTRACT` with `CORRESPONDING` take each pair of numbers, whatever their usage is** (HRLHLHPDF60U, HRLHLHPDF40Q): `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` and `BINARY-DOUBLE`, which have no picture, and for Micro Focus `PIC X(n)` with `COMP-X` or `COMP-5` too. An earlier Cobaltite left such pairs out without a word, and `AMOUNT` stayed 5:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NEW-ONES.
          05 AMOUNT BINARY-LONG VALUE 1.
          05 PIECES PIC 9(4) VALUE 1.
       01 ALL-OF-THEM.
          05 AMOUNT BINARY-LONG VALUE 5.
          05 PIECES PIC 9(4) VALUE 5.
       01 SHOWN PIC 9(4).
       PROCEDURE DIVISION.
           ADD CORRESPONDING NEW-ONES TO ALL-OF-THEM
           MOVE AMOUNT OF ALL-OF-THEM TO SHOWN
           DISPLAY SHOWN " " PIECES OF ALL-OF-THEM
           GOBACK.
```

```text
0006 0006
```

To keep the older result, give one of the two items another name.

**With Micro Focus such a pair can end the run.** Where the result does not fit the bytes of the item, as 100 and 100 in `BINARY-CHAR`, the statement stops as the `ADD` of the two items does (HRLHLHPDF60TU903):

```text
a size error without ON SIZE ERROR, where the result does not fit the bytes of the target
```

Write `ON SIZE ERROR`, with which the item keeps its value and the other pairs are added, or take a larger item, as `BINARY-SHORT`. `cobaltite java` does not translate a statement with `ON SIZE ERROR` whose target is a binary item, as here: it refuses it with `not supported in Java: …`; `run` and compiled programs execute it.

With GnuCOBOL a pair of `PIC X(n) COMP-5` is still left out, though cobc 3.2 adds it: not yet. Describe the items with as many 9s as the bytes hold, and the record stays as it is ([layout](../dialects/gnucobol-layout.md)): `PIC X(1)` to `PIC X(8)` as `9(2)`, `9(4)`, `9(7)`, `9(9)`, `9(12)`, `9(14)`, `9(16)` and `9(18)`. So `PIC X(2) COMP-5` becomes `PIC 9(4) COMP-5`; `9(2)` would have one byte.

<a id="display-signs"></a>
## What DISPLAY shows of numbers (Micro Focus)

**`DISPLAY` and `EXHIBIT` show the digits without a decimal point, and a number with `S` always with its sign, `+` or `-`.** Where the sign is depends on the description:

| Item | -12 is shown as | Digits |
| --- | --- | --- |
| `PIC S9(3)`, also with `SIGN TRAILING` | `012-` | those of the picture |
| `PIC S9(3) SIGN LEADING`, also from the clause of the group, `NUMERIC SIGN` or the directive `SIGN"LEADING"` | `-012` | those of the picture |
| `SIGN ... SEPARATE` | where the sign is stored | those of the picture |
| `PIC S9(3) COMP-3`, `PACKED-DECIMAL` | `-012` | those of the picture |
| `PIC S9(3) COMP` | `-012` | those of the picture, one more with `NOTRUNC` |
| `PIC S9(3) COMP-5` | `-0012` | one more than the picture |

A number without `S` has no sign. `COMP-X` is shown as `COMP-5` without `S`: one digit more than the picture, 3 for `PIC X`, 5 for `PIC X(2)`, 10 for `PIC X(4)`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N-ZONED PIC S9(3) VALUE -12.
       01 N-FRONT PIC S9(3) SIGN LEADING VALUE -12.
       01 N-PACKED PIC S9(3) COMP-3 VALUE -12.
       01 N-BYTE PIC X COMP-X VALUE 12.
       PROCEDURE DIVISION.
           DISPLAY "ZONED " N-ZONED
           DISPLAY "FRONT " N-FRONT
           DISPLAY "PACKED " N-PACKED
           DISPLAY "BYTE " N-BYTE
           GOBACK.
```

It shows:

```text
ZONED 012-
FRONT -012
PACKED -012
BYTE 012
```

- That the sign of `COMP-3` is in front no page tells; printed runs of three compilers of Micro Focus have it so ([evidence](../evidence/micro-focus.md#mf-display-signs)). So `run`, `compile` and `java` name `run.display-numbers` among the rules which are only assumed. For a form which is sure, move the number to an edited item.
- `COMP-X` with `S` is refused, as the page does not allow it (HRLHLHCLANU943): leave out the `S`, or write `COMP-5`.
- A dialect of the IBM mainframe has other signs: at 3.0 [as below](#release-30-with-a-dialect-of-the-mainframe), from 4.0 on by [`DISPSIGN`](directives.md#dialects-of-the-mainframe).

### COMP-3 with directives of the mainframe

**With `VSC2`, `OSVS`, `DOSVS`, `COBOL370`, `ENTCOBOL`, `MVS` or `OS390` and no `DIALECT`, and with a `DIALECT` of the mainframe before 4.0, `DISPLAY` of `COMP-3` with a sign is refused before the run** ([`UDT078`](../unspecified-behaviour.md#registered-points)). The program above with `$SET VSC2` gives the message:

```text
not supported: DISPLAY of N-PACKED, COMP-3 with a sign, with a directive or dialect of the IBM mainframe, as the vendor tells that the sign is not shown there (KB 2315), and its book that it is a separate one (HRLHLHPDF80D); MOVE it to an item of USAGE DISPLAY or an edited one and show that
```

Move the number to an item of `USAGE DISPLAY` or an edited one:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N-PACKED PIC S9(3) COMP-3 VALUE -12.
       01 N-ZONED PIC S9(3).
       01 N-EDITED PIC -(3)9.
       PROCEDURE DIVISION.
           MOVE N-PACKED TO N-ZONED N-EDITED
           DISPLAY "ZONED " N-ZONED
           DISPLAY "EDITED " N-EDITED
           GOBACK.
```

```text
ZONED 012-
EDITED  -12
```

- If the directive is not needed, take it out, or write `NOVSC2` after it.
- `--unspecified UDT078=unguaranteed` shows the sign as `DISPSIGN"COMPAT"` of 4.0 does, with a warning: `01K` for -12, `012` for 12. It needs `SIGN"EBCDIC"`, which the dialects set and `VSC2` does not.

### Release 3.0 with a dialect of the mainframe

**With release 3.0 (`--dialect MF:VC-3.0 --rules MF`) and a `DIALECT` such as `"ENTCOBOL"`, a number of `USAGE DISPLAY` is shown with the characters which are stored**, as the release notes of 3.0 have it:

| Program | An earlier Cobaltite | Now |
| --- | --- | --- |
| -12 in `PIC S9(3)` | `012-` | `01K` |
| the same with `CHARSET"ASCII"` | `012-` | `01r` |
| 12 in `PIC S9(3)` | `012+` | `01B` |
| 2.1 to 2.3 Update 2 | `012-` | `012-` |

For a separate sign write `SIGN TRAILING SEPARATE`, which makes the item one byte longer, or move the number to an edited item such as `PIC -(3)9`.
