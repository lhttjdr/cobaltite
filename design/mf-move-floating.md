# MOVE of COMP-1 and COMP-2 to fixed-point items (Micro Focus)

Which digits a fixed-point item gets from an internal floating-point one. Cases: [cases/mf-move-floating.tsv](cases/mf-move-floating.tsv). Sources: [evidence](../docs/evidence/micro-focus.md#mf-move-floating).

## Purpose and limits

- A `MOVE` cuts the exact binary value of the sender: 8.7 to `PIC 9V9` gives 8.6. No warning, no registered point.
- Only Micro Focus. IBM rounds, and GnuCOBOL cuts the binary value too.
- Arithmetic and comparisons with floating-point items are `UAR001`, but for [stores which are alike in any case](mf-directive-values.md#stores-into-comp-1-and-comp-2), and are not here, but for the example of the manual (MFL-031).

## Parts

- run and compiled programs: the conversion in `cobaltite-runtime`; Java: `Number.java`. The three give the same digits.
- `check` and the graph treat it as any `MOVE`.

## Steps

1. Take the exact binary value of the sender as a decimal number.
2. Cut it, towards zero, to the decimals of the receiver.
3. Store it by the rules of any `MOVE`: digits in front which do not fit are cut, an unsigned receiver has no sign, an edited one is edited.

## Decisions

- **The exact value, not the accurate digits.** The manual shows 2.3 through a `COMP-2` as 2.29. 2.3 is 2.29999999999999982, and 15 or 16 digits of it are 2.3, which would give 2.30 (prwrit, "Avoiding Data Inaccuracies").
- **The example is a `COMPUTE`.** For `MOVE` it is taken together with the rule that a `MOVE` cuts low-order digits (HRLHLHCLANU036).
- **`FP-ROUNDING` does not change a `MOVE`.** Its page speaks of calculations.
- **A decimal number is stored in a `COMP-1` or `COMP-2` as the nearest one** (MFL-020). No page tells it; the pages promise IEEE support.

## Refusals

None for this `MOVE`.

## Known limits

- About four of ten numbers with one or two decimals lie a little below their decimal value in binary, so a receiver with the same decimals shows one less in the last place. A lint note is not there yet.
- `COMPUTE N = F` is refused as `UAR001`, though the manual shows the result of this simplest form (MFL-031).
- External floating-point items and moves to alphanumeric items are not there yet.
