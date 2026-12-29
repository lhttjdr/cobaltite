# Boolean expressions and functions of Micro Focus

How boolean expressions, conditions and the two boolean functions run. Which places run and which are refused: [compatibility](../docs/dialects/compatibility/README.md). Cases: [cases/mf-boolean-items.tsv](cases/mf-boolean-items.tsv); those that run in all three ways are in [cases/strings-functions.tsv](cases/strings-functions.tsv) (STF-377 to STF-396).

## Purpose and limits

- `B-AND`, `B-OR`, `B-XOR`, `B-EXOR` and `B-NOT` with boolean operands, in `COMPUTE`, comparisons, conditions and `EVALUATE`; `BOOLEAN-OF-INTEGER` and `INTEGER-OF-BOOLEAN`.
- The same operators with numbers are arithmetic, and not part of this page.
- `java` and `compile` refuse each program with a bit data item. Expressions of literals and functions run there.

## Parts

| Part | What |
| --- | --- |
| `booleanCondition`, `booleanAtom`, `bitwiseStart` in `crates/cobaltite-grammars/kg/Cobol.kg` | An expression as a condition, `ALL` with a boolean literal in one |
| `crates/cobaltite-ir/src/booleans.rs` | Lengths, operators, `COMPUTE`, conditions and the two functions |
| `crates/cobaltite-ir/src/bits.rs` | Bit data items, `MOVE` and comparisons |
| `TextFunction::Boolean`, `TextFunction::BooleanOfInteger`, `NumberFunction::OfBoolean` in `crates/cobaltite-runtime/src/calls.rs` | The values, for run and compiled programs |
| `booleans`, `booleanOfInteger`, `integerOfBoolean` in `crates/cobaltite-java/src/Cobol.java` | The same in Java |

## Data and states

A boolean value is a text of the characters `0` and `1`, one for each position, the first on the left. Its length is one of (`Positions`):

| Length | Of what |
| --- | --- |
| `Fixed` | an item, a literal, `BOOLEAN-OF-INTEGER` with a literal as argument-2 |
| `Varying` | `BOOLEAN-OF-INTEGER` with an item as argument-2 |
| `Any` | `ZERO` and `ALL` with a literal: that of the other operand |

## Steps

1. `COMPUTE` with a boolean receiver or operand is taken as the boolean format (HRLHLHPDF809).
2. The expression is computed once, then moved to each receiver by the rules of `MOVE`.
3. A condition has one position, and is true for `1` (Manipulating Bits of Visual COBOL 11.0).
4. `EVALUATE`: with `TRUE` or `FALSE` on one side the other is a condition; otherwise the two are equal or not (HRLHLHPDF903).

## Decisions

- Operands of different lengths are UDT070 and not filled without a word: the page of `COMPUTE` tells only the length of the result ([search](../docs/evidence/micro-focus.md#mf-boolean-expressions)).
- `BOOLEAN-OF-INTEGER` of 0 is UDT071: "a positive integer" there, "a positive nonzero integer" for the other argument.
- `INTEGER-OF-BOOLEAN` takes at most 64 positions, the most of a boolean item (HRLHLHPDF40G).

## Refusals

UDT070, UDT071 and the rows with the state `refused`. All but `BOOLEAN-OF-INTEGER` of an item which is 0 come before the program runs.

## Known limits

- `PIC 1` with `USAGE DISPLAY`, and bit items in the statements and functions not named here, are not executed yet.
