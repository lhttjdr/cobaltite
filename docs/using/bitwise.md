# When an operand of B-AND, B-OR, B-XOR or B-NOT is refused (Micro Focus)

What to change when `run`, `compile` or `java` refuses an arithmetic expression with a bitwise operator.

Related: [numbers](numbers.md) · [strict mode](strict.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**The operands have to be `COMP-5` or `COMP-X` items without a sign and without decimals, or numeric literals** (HRLHLPDF603S002). The remedy is nearly always the same: put the value into such an item first.

| Operand | What happens | What to write |
| --- | --- | --- |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-1`, `COMP-2`, a function | refused before the run: the page does not allow it | `MOVE` it to a `COMP-5` item, and that item as the operand |
| An item with a sign, or a negative literal | refused before the run, point `UAR016` | `MOVE` it to a `COMP-5` item without a sign, if it is never negative |
| A computed operand, as in `A B-AND B - 1` | the program stops at the statement if the value is below zero, point `UAR016`, or larger than the largest item in the operands can hold, point `UAR017`. `B-AND` stops only if its result is larger | nothing, if neither happens. Otherwise `COMPUTE` it into a `COMP-5` item which can hold it, and that item as the operand |
| `B-NOT` of a literal, or of what `+`, `-`, `*`, `/` or `**` compute | refused before the run, point `UAR017` | `B-NOT` of an item with the value, whose size counts. `B-NOT (A B-OR B)` runs, with the size of the larger item |
| `B-OR`, `B-XOR` with a literal which is larger than every item in the operands, as in `A B-OR 70000` with two bytes | refused before the run, point `UAR017` | `MOVE` the literal to an item which can hold it |
| An item with decimals or with `P` in its picture, or a quotient | refused before the run, point `UAR018` | `COMPUTE` into a `COMP-5` integer first |
| `B-NOT` next to another unary operator, as in `- B-NOT A` and `B-NOT - A` | refused before the run: not allowed (HRLHLPDF603S003) | `- (B-NOT A)`. `B-NOT (- A)` has an operand with a sign: see above |
| An item of more than 8 bytes, or a computed value of more than 127 bits | refused before the run; the value at the statement: not yet | nothing for now |

The example on the page of the releases 6.0 to 12.0 is refused by the first row: it has `n2 b-or n1`, and `n1` is `DISPLAY`. The page of 2.1 to 5.0 has `n3`, which is `COMP-5`, and runs.

No page tells the result at the three points, so no level of `--unspecified` accepts them ([list](../unspecified-behaviour.md#registered-points)).

This program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           COMPUTE FLAG-D = FLAG-N B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

with the message:

```text
of USAGE COMP, is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals
```

With an item of `COMP-5` it shows `0002`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-B PIC 9(4) COMP-5.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           MOVE FLAG-N TO FLAG-B
           COMPUTE FLAG-D = FLAG-B B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

`B-NOT` of a sum takes a statement of its own. These lines, in place of the `COMPUTE`, show `0008`:

```cobol
           ADD 1 TO FLAG-B
           COMPUTE FLAG-D = B-NOT FLAG-B B-AND 15
```

## Order and size

- The order without parentheses is: `B-NOT` and a sign, `**`, `*` and `/`, `+` and `-`, `B-AND`, `B-XOR` and `B-EXOR`, `B-OR`, and a relation after all of them (HRLHLPDF603U007). So `A B-AND B = A` compares `A B-AND B` with `A`.
- `B-NOT` turns over all bits of the bytes of its item, not only the digits of the picture: `B-NOT` of 2 in two bytes is 65533. After `B-AND`, `B-OR` or `B-XOR` in parentheses these are the bytes of the largest item in them.
- A subscript can have them, as in `E(I B-OR 1)`, with the same rules for the operands (HRLHLHCLANU045F002).
- The operators came with Server Express 4.0 SP2 and Net Express 5.0. For an earlier version [strict mode](strict.md) reports them.
