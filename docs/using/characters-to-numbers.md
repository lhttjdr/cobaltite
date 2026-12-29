# A MOVE of characters to a number (GnuCOBOL)

With the dialect `GC`, a `MOVE` of characters to a number makes the number as cobc 3.2 does. Older versions of Cobaltite took each character as a digit, so programs which move text with spaces, a sign or a point get another result.

Related: [numbers](numbers.md) · [the rules](../execution/semantic-rules.md) · [all docs](../README.md)

```cobol
       identification division.
       program-id. amounts.
       data division.
       working-storage section.
       01 typed         pic x(6).
       01 pieces        pic 9(6).
       01 amount        pic s9(4)v99.
       procedure division.
       main-paragraph.
           move "12" to typed.
           move typed to pieces.
           display "pieces: " pieces.
           move " -1.5" to typed.
           move typed to amount.
           display "amount: " amount.
           stop run.
```

It shows `pieces: 000012` and `amount: -0001.50`. Older versions showed `pieces: 120000`, and another number for the amount.

## Who is affected

- Programs with `--dialect GC` that move an alphanumeric item, a part of one or the result of a function to a numeric or numeric-edited item, or `UNSTRING` into a numeric item.
- `READ INTO` and `RETURN INTO`, which move [the characters of the record](read-into.md#gnucobol).
- `RETURN-CODE` and `SORT-RETURN` have [rules of their own](#return-code-and-sort-return).
- Not affected: text of digits only, floating-point receivers (`COMP-1`, `COMP-2`), and other dialects.

## What counts as a number

- Digits, with one `+` or `-` before them and one decimal point.
- Spaces, tabs, line ends and commas anywhere: they count for nothing. With `DECIMAL-POINT IS COMMA` the comma is the point, and the point counts for nothing. Where only some programs of a run have the clause, that of the program with the `MOVE` counts.
- Other text gives zero in `COMP`, `COMP-3` and `COMP-5` items, in items with decimals and in numeric-edited items.

## When the program stops

Text which is no number, such as `12-`, and an integer of `USAGE DISPLAY` as the receiver:

```text
not supported: a MOVE of characters which are no number to an integer of USAGE DISPLAY
```

cobc leaves some of the digits or zero there, by the place of the other characters, so the program stops instead of guessing. Take the number with `NUMVAL`, which also knows a sign after the digits:

```cobol
       identification division.
       program-id. credit.
       data division.
       working-storage section.
       01 typed         pic x(6) value "12-".
       01 pieces        pic s9(6).
       procedure division.
       main-paragraph.
           compute pieces = function numval(typed).
           display "pieces: " pieces.
           stop run.
```

It shows `pieces: -000012`.

These are refused too, before anything runs:

- `MOVE "-5" TO N`, a literal in quotes which is not all digits, to an integer of `USAGE DISPLAY` or a `COMP-3` item. Nothing runs. Write the number without quotes: `MOVE -5 TO N`.
- **The result of a character function whose argument is a number with a sign or a numeric-edited item with a sign,** such as `MOVE FUNCTION UPPER-CASE(N) TO M` with `N PIC S9(3)`, to a numeric or numeric-edited item. cobc keeps the sign for some functions and receivers and loses it for others. Move the number itself: `MOVE N TO M`. An edited item with a currency symbol, `*`, `/`, `V` or `P` in its picture is refused too, and one with only digits, spaces, commas and a point runs.

## RETURN-CODE and SORT-RETURN

**An alphanumeric item of up to 9 characters gives another number there.** cobc takes each character as a digit, also a space, which counts as 0.

```cobol
       identification division.
       program-id. codes.
       data division.
       working-storage section.
       01 typed         pic x(5) value "12".
       01 pieces        pic 9(5).
       procedure division.
       main-paragraph.
           move typed to return-code.
           display "at once: " return-code.
           move typed to pieces.
           move pieces to return-code.
           display "by a number: " return-code.
           move 0 to return-code.
           stop run.
```

It shows `at once: +000012000` and `by a number: +000000012`.

- **Remedy:** move the characters to a numeric item first, and that to `RETURN-CODE`, as the program does.
- An item of 10 characters or more, and the result of a function such as `TRIM`, give the number as in other receivers.
- **Refused:** a part of an item of up to 9 characters, such as `MOVE typed(1:2) TO RETURN-CODE`, as cobc takes characters beside it, and a literal in quotes which is not all digits.
