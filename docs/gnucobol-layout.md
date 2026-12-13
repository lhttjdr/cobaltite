# Record layouts of GnuCOBOL

How cobc 3.2 lays out records, with its default configuration (`-std=default`),
64-bit. This is what `--dialect GC` follows: sizes are in
[storage.rs](../crates/cobaltite-semantics/src/storage.rs), offsets in
[layout.rs](../crates/cobaltite-semantics/src/layout.rs).

## Rules

- `COMP`, `BINARY`, `COMP-4`, `COMP-5`: 1, 2, 4 or 8 bytes, the fewest which hold
  the digits.
- `COMP-X`, `COMP-N`: the fewest bytes which hold the digits, also 3, 5, 6 or 7.
- `COMP-6`: two digits per byte, without a sign.
- `COMP-5` with `PIC X(n)`, n up to 8: as a number of 2, 4, 7, 9, 12, 14, 16 or 18
  digits, so `PIC X(3) COMP-5` takes 4 bytes.
- `INDEX` takes 4 bytes, `POINTER` and `PROGRAM-POINTER` 8.
- `PIC 1` takes a byte per position for `DISPLAY`. With `USAGE BIT` the positions
  are packed, but each item starts at a byte of its own.
- `SYNCHRONIZED` on a group is ignored; its items do not inherit it.
- Slack bytes are put directly before the item, inside of its group. The
  elements of a table are padded at the position of the last item, which moves to
  the end of the element.
- `SIGNED-LONG`, `UNSIGNED-LONG` and `BINARY-C-LONG` are a `long` of C, which has
  4 bytes on 64-bit Windows and 8 on 64-bit Linux. They are reported as
  uncertain.

The source of cobc alone is not enough to tell: rules which were read from it were
wrong for `PIC 1`, the `long` items and `SYNCHRONIZED` on groups, until they were
measured.

## Comparing with the compiler

[compare_layouts.rs](../crates/cobaltite-semantics/examples/compare_layouts.rs)
compiles and executes random records, and compares where their items are:

    cargo run --release -p cobaltite-semantics --example compare_layouts -- \
        --cobc <path of cobc> --seed 77 --programs 25

On Windows cobc needs `COB_CONFIG_DIR`, the folder `share/gnucobol/config` of its
installation, if it is not started from its own shell. There were no differences
in 12,266 items. `OCCURS DEPENDING ON` is not compared.
