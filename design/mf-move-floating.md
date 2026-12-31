# MOVE of COMP-1 and COMP-2 to fixed-point items (Micro Focus)

Which digits a fixed-point item gets from an internal floating-point one. Cases: [cases/mf-move-floating.tsv](cases/mf-move-floating.tsv). Sources: [evidence](../docs/evidence/micro-focus.md#mf-move-floating).

## Purpose and limits

- A `MOVE` cuts the exact binary value of the sender: 8.7 to `PIC 9V9` gives 8.6. No warning, no registered point.
- Only Micro Focus. IBM rounds, and GnuCOBOL cuts the binary value too.
- Arithmetic and comparisons with floating-point items are `UAR001` and are not here, but for a `COMPUTE` of one item alone (MFL-031 to 034). [Stores which are alike in any case](mf-directive-values.md#stores-into-comp-1-and-comp-2) run too.

## Parts

- run and compiled programs: the conversion in `cobaltite-runtime`; Java: `Number.java`. The three give the same digits. The rule `run.moved-floats` (nearest for Micro Focus, toward zero for GnuCOBOL) decides it: `Floating::put_moved` and `Cobol.nearestFloats` follow it, and lowering for constants with `with_nearest_floats`.
- `check` and the graph treat it as any `MOVE`.

## Steps

1. Take the exact binary value of the sender as a decimal number.
2. Cut it, towards zero, to the decimals of the receiver.
3. Store it by the rules of any `MOVE`: digits in front which do not fit are cut, an unsigned receiver has no sign, an edited one is edited.

## Decisions

- **A `COMPUTE` of one item alone is no operation.** The manual shows its result, so it is not `UAR001`: the exact value is cut, or rounded with `ROUNDED` (`float_alone` of `statements.rs`). `UAR001` stays for what an item gives to an operation with another operand and to a comparison, and for storing a computed result into a floating-point item.
- **The exact value, not the accurate digits.** The manual shows 2.3 through a `COMP-2` as 2.29. 2.3 is 2.29999999999999982, and 15 or 16 digits of it are 2.3, which would give 2.30 (prwrit, "Avoiding Data Inaccuracies").
- **The example is a `COMPUTE`.** For `MOVE` it is taken together with the rule that a `MOVE` cuts low-order digits (HRLHLHCLANU036).
- **`FP-ROUNDING` does not change a `MOVE`.** Its page speaks of calculations.
- **A decimal number is stored in a `COMP-1` or `COMP-2` as the nearest one** (MFL-020): the powers of 2 are added "that comes closest to the required value" (prwrit 1.4.4 of Object COBOL 4.1, 1.3.4 of Server Express 2.0).

## Refusals

None for this `MOVE`.

## Known limits

- About four of ten numbers with one or two decimals lie a little below their decimal value in binary, so a receiver with the same decimals shows one less in the last place. A lint note is not there yet.
- Moves between COMP-1 or COMP-2 and alphanumeric items are not there yet. External floating-point items are on their own page: [mf-external-floating.md](mf-external-floating.md).
