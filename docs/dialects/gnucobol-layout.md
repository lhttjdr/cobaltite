# Record layouts of GnuCOBOL

How GnuCOBOL 3.2 lays out records, which `--dialect GC` follows.

Related: [semantic-rules](../execution/semantic-rules.md) · [typedef](typedef.md) · [compatibility](compatibility/README.md) · [all docs](../README.md)

How cobc 3.2 lays out records, with its default configuration (`-std=default`),
64-bit. This is what `--dialect GC` follows: sizes are in
[GC.toml](../../crates/cobaltite-rules/rules/GC.toml), offsets in
[layout.rs](../../crates/cobaltite-semantics/src/layout.rs).

- An item of `PIC X(n) COMP-5` with a level 88 directly under it stays characters: `MOVE 5` stores `5 ` (X"3520"), `ADD` is refused, and a `VALUE` at the level 88 is right (measured with cobc 3.2).
## Rules

- `COMP`, `BINARY`, `COMP-4`, `COMP-5`: 1, 2, 4 or 8 bytes, the fewest which hold
  the digits.
- `COMP-X`, `COMP-N`: the fewest bytes which hold the digits, also 3, 5, 6 or 7.
- `COMP-6`: two digits per byte, without a sign.
- `COMP-5` with `PIC X(n)`, n up to 8: as a number of 2, 4, 7, 9, 12, 14, 16 or 18
  digits, so `PIC X(3) COMP-5` takes 4 bytes.
- `COMP-9` is the same as `COMP-1`, and `COMP-10` and `COMP-15` the same as `COMP-2`.
- An item with a literal of characters as its `VALUE` needs no picture.
- `PIC LX(10) DEPENDING ON N` takes 10 bytes, whatever `N` is.
- `INDEX` takes 4 bytes, `POINTER` and `PROGRAM-POINTER` 8.
- `PIC 1` takes a byte per position for `DISPLAY`. With `USAGE BIT` the positions
  are packed, but each item starts at a byte of its own.
- `SYNCHRONIZED` on a group is ignored; its items do not inherit it.
- Slack bytes are put directly before the item, inside of its group. The
  elements of a table are padded at the position of the last item, which moves to
  the end of the element.
- `SIGNED-LONG`, `UNSIGNED-LONG` and `BINARY-C-LONG` are a `long` of C, which has
  4 bytes on 64-bit Windows and 8 on 64-bit Linux. With `GC` alone they are reported as
  uncertain. `--rules GC,GC-LP64` gives them 8 bytes, as on Linux and macOS, and
  `GC,GC-LLP64` 4, as on Windows. Measured with cobc 3.2 on Linux x86-64 and of MSYS2 on
  Windows: they are then as `BINARY-DOUBLE` and `BINARY-LONG`, also with `SYNCHRONIZED`.

The source of cobc alone is not enough to tell: rules which were read from it were
wrong for `PIC 1`, the `long` items and `SYNCHRONIZED` on groups, until they were
measured.

## Comparing with the compiler

[compare_layouts.rs](../../crates/cobaltite-semantics/examples/compare_layouts.rs)
compiles and executes random records, and compares where their items are:

    cargo run --release -p cobaltite-semantics --example compare_layouts -- \
        --cobc <path of cobc> --seed 77 --programs 25

On Windows cobc needs `COB_CONFIG_DIR`, the folder `share/gnucobol/config` of its
installation, if it is not started from its own shell. There were no differences
in 12,266 items.

## OCCURS DEPENDING ON

Another 11,509 items were compared, with `-std=default`, `ibm` and `mf`, where a third of
the records ends with such a table; all were where they should be. But cobc 3.2 has errors in the length of these records, which we do
not follow:

- With `-std=default` and `ibm`, it adds up the lengths of the items in the record. So
  slack bytes before the table are missing from the length, and items with `REDEFINES`
  count twice. `DISPLAY` of such a record shows bytes which are behind it, and `MOVE ALL`
  overwrites them.
- With `-std=ibm`, the place of items after the table is worked out the same way, so an
  item with `REDEFINES` there is behind the one which it redefines.

So programs where items follow the table in a record with `REDEFINES` are not executed by these rules.
Nor are those where a table has one with `OCCURS DEPENDING ON` in it: with `-std=ibm`, cobc finds an
occurrence where it is with all that there can be in those before it, but an item in the occurrence where
it is with as many as there are.

Another difference is that with `-std=ibm` a group with the number in it also is only as long as the number
says when something is moved to it. The manual of IBM says that it gets all it has room for, unless
something follows it in the record.

Otherwise, with `-std=ibm` items after the table move with the number of occurrences, as
with IBM's compiler. With `-std=mf` they stay behind the room for all of them, which is what
Micro Focus does by default, but they move after a group with such a table in it. With
`-std=default` there can be nothing after the table.

## Other configurations

The other `-std` of cobc 3.2 were measured the same way, 64-bit, with seeds 77 and 4242 and
25 programs each, and also their `-strict` forms. With these rules there were no differences:

| `-std` | `--rules` | Unlike `-std=default` |
| --- | --- | --- |
| `default`, `cobol2002`, `cobol2014`, `xopen` | `GC` | |
| `ibm` | `GC,GC+IBM` | `BINARY` and `COMP` take 2, 4 or 8 bytes |
| `mf` | `GC,GC+MF` | binary items take the fewest bytes which hold the digits, also 3, 5, 6 or 7; `COMP-5` with `PIC X(n)` takes n bytes; `SYNCHRONIZED` puts no slack bytes before any item |
| `cobol85` | `GC,GC+COBOL85` | `SYNCHRONIZED` puts no slack bytes before any item |
| `mvs`, `realia` | `GC,GC+MVS` | `BINARY` and `COMP` take 2, 4 or 8 bytes |
| `bs2000` | `GC,GC+BS2000` | the layout of `mvs`; `COMP` is cut to its picture, and a `PERFORM` stays active with one count as with `-std=default` |
| `acu` | `GC,GC+ACU` | `COMP-1` is a binary item of 2 bytes |
| `rm` | `GC,GC+RM` | both of the last two |
| `gcos` | `GC,GC+GCOS` | 2, 4 or 8 bytes, and its words for usages: `COMP` is `COMP-3`, `COMP-1` `BINARY-SHORT`, `COMP-2` `BINARY-LONG`, `COMP-5` and `COMP-8` `PACKED-DECIMAL`, `COMP-9` `FLOAT`, `COMP-10` `FLOAT-LONG` and `COMP-15` `FLOAT-EXTENDED` |

Programs run with `GC,GC+MVS`, `GC,GC+BS2000`, `GC,GC+ACU` and `GC,GC+RM` as well, with what was not measured refused where a program uses it:

- `run.accept`, as `ACCEPT` is on the screen with both: `ACCEPT` from the console and `SYSIN` is refused with its name.
- With `GC,GC+ACU` also `DISPLAY` without `UPON` and `DISPLAY UPON CONSOLE`, which are on the screen too (`console-is-crt: yes` in `acu-strict.conf`; the probes ran with `-fno-console-is-crt`). `DISPLAY UPON SYSOUT` runs. `-std=rm` has `console-is-crt: no`.

The others still lack a rule which every program needs.

To measure the layouts, the tool takes `--std`, which it passes to cobc in a configuration of its own: it
includes the one of that `-std`, and writes to the console, as `acu` and `realia` otherwise
show `DISPLAY` on the screen. It finds the places of the items with `BINARY-DOUBLE UNSIGNED`
and `ADDRESS OF`, with `-freserved` for the words which some configurations do not reserve,
and leaves out the usages which cobc does not compile with that `-std`. `cobol85` and `xopen`
have no `ADDRESS OF`, so for these `--words default` gives cobc the reserved words of
`default`; their own only have the aliases of the standard. For `gcos` this cannot be done, as
its words change what the usages are. The parser gets the words of the rules.

32-bit was not measured, as there was no cobc for it.

How programs are executed with these was measured afterwards with the programs of `cobaltite probe`
(`crates/cobaltite-rules/tests/probe/cobc-3.2-*.txt`). Programs are executed with `GC+MVS`, and those of `bs2000` with `GC+BS2000`; with
the others some rules could not be measured, so programs are refused. These rules are not yet checked only where a program needs them.
