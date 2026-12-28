# When a MOVE or a comparison of a number stops the program (Micro Focus)

What to change or set when a program stops because the value of a binary item has more digits than its picture.

Related: [semantic rules](../execution/semantic-rules.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**The program stops at the statement, during the run: what it showed and wrote before stays.** `run`, a compiled program and Java do the same. The best remedy is [a MOVE to a DISPLAY item first](#keep-all-digits), which keeps all digits.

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
