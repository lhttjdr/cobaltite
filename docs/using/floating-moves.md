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
