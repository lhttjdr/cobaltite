# MOVE of COMP-1 and COMP-2 to fixed-point items (Micro Focus)

Which digits a fixed-point item gets from an internal floating-point one. Cases: [cases/mf-move-floating.tsv](cases/mf-move-floating.tsv). Sources: [evidence](../docs/evidence/micro-focus.md#mf-move-floating).

## Purpose and limits

- The pages settle that a `MOVE` cuts and does not round. They do not tell which value is cut: the binary value, or its accurate digits. Where both give the same digits the program runs; elsewhere it is a registered point.
- Only Micro Focus. IBM rounds, and GnuCOBOL cuts the binary value.
- Arithmetic and comparisons with floating-point items are `UAR001` and are not here.

## Parts

- run and compiled programs: the conversion in `cobaltite-runtime`; Java: `Number.java`. The three give the same digits and the same message.
- `check` names the `MOVE`; the graph does not change.

## Steps

1. Take the exact binary value of the sender as a decimal number.
2. Cut it to the decimals of the receiver.
3. Cut also the value rounded to its accurate digits: 7 for `COMP-1`; 16 and 15 for `COMP-2`. The 15 digits are left out for an integer, which the item holds exactly.
4. All equal: store it, by the rules of any `MOVE`. Else ask the point before any receiver of the statement is changed.

## Decisions

- **`COMP-2` is tested with 15 digits too.** 8.7 is 8.699999999999999289, and its 16 digits are 8.699999999999999, so 16 alone would pass 8.6 without a word. The pages say 16 digits in one place and 15 to 16 in another.
- **`COMP-1` needs its 7 digits only.** Every number of up to 5 digits with one or two decimals comes back from 7 digits; the same holds for `COMP-2` and 15 digits.
- **The value decides, so the point is asked during the run.** A refusal before the run would stop programs whose values are exact.
- **About four of ten decimal values are touched:** of the numbers with one or two decimals, 40 % and 48 % lie a little below their decimal value in binary, so a receiver with the same decimals differs.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| a new one: which value of a floating-point item a `MOVE` cuts | MFL-003, 004, 007, 009 to 012, 014, 016, 017, 019 | the exact binary value |

## Known limits

- How a decimal number is stored in a `COMP-1` or `COMP-2` by a `MOVE`, as the nearest number or the cut one, is not told either (MFL-020). It is stored as the nearest.
- External floating-point items and moves to alphanumeric items are not there yet.
