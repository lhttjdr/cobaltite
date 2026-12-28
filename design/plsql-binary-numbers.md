# BINARY_FLOAT and BINARY_DOUBLE in the interpreter of PL/SQL

## Purpose and limits

The last digit of the elementary functions, the special values of POWER, and the sign of a zero. The rest of these types is in [the evidence](../docs/evidence/plsql.md#plsql-binary-float); users read [the guide](../docs/using/input/interpreters.md).

Cases: [cases/plsql-binary-numbers.tsv](cases/plsql-binary-numbers.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-plsql/src/elementary.rs` | EXP, LN, LOG, POWER, ATAN2, the trigonometric and the hyperbolic functions |
| `crates/cobaltite-plsql/src/binary.rs` | Arithmetic, conversions, CEIL to TRUNC, `is_folded` |
| `crates/cobaltite-plsql/src/functions.rs` | GREATEST, LEAST, TO_BINARY_FLOAT |
| `crates/cobaltite-plsql/src/run.rs` | The initial value of a declaration |

`run` and compiled programs share the code. Java has no interpreter of PL/SQL.

## Data and states

A value is an `f32` or an `f64`, and a zero keeps its sign in it. The text form shows no sign, so only a division, ATAN2 and POWER tell a -0.

## Steps

1. The operands are converted to the higher type of the two.
2. The operation is done in that type; BINARY_FLOAT is rounded after each one.
3. Where Oracle gives a zero without a sign, 0 is added to the result, which changes no other value.

## Decisions

| Decision | Reason |
| --- | --- |
| No function of the C library | It differs by system: `SINH(2d)` had another last digit on Windows. The test `only_here` holds it |
| `pxfm`, with the formulas of fdlibm for SINH, COSH and TANH | Of 42000 values 11 have another last digit than Oracle's; with `libm` alone 2820 |
| `Frame::folded` has the constants which Oracle's compiler computes | Only with these does an initial value lose the sign of its zero |
| GREATEST and LEAST as at PLSQL_OPTIMIZE_LEVEL 2 | It is the default of the database |

## Refusals

None here.

## Known limits

- EXP, SIN and COSH have another last digit than Oracle's for a few values, as its own algorithm is not known.
- The last digits were measured on x86-64 with Linux only. The crates compute them without the system, but no other processor was measured.
- A constant of a package never counts as computed by the compiler, so `-5d * PKG.K` in an initial value keeps the sign of a zero. What Oracle does there was not measured.
