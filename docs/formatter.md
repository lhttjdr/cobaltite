# Formatter: `cobaltite format` (design)

`cobaltite format` changes the layout of a COBOL source file and nothing else. This page is its
design, built in the steps at the end, each with its tests; all the steps are done.

## What it guarantees

- **The program stays the same.** The syntax tree of the result is the tree of the input, apart
  from whitespace, line breaks and the columns of tokens. Each run checks this before it writes,
  and the tests check it for every file they format.
- **Formatting twice gives what formatting once gave** (idempotence), checked by the tests.
- **Only the file itself changes.** The file is parsed without preprocessing, so what COPY brings
  in and what REPLACE or REPLACING makes is never in it. The COPY statement stays as written, and
  a copybook is formatted only when it is the file given.
- **What it cannot format, it refuses, and says why.** It does not guess, and leaves the file as
  it is. Refused:
  - text the parser did not understand (`unknown` nodes, skipped tokens; `not_understood`);
  - a source format it cannot tell;
  - characters which the encoding of the file cannot hold.

## Source formats

The format is that of each line, as the parser has it. The options set it, and `$SET
SOURCEFORMAT"..."` of Micro Focus and `>>SOURCE FORMAT` switch it within a file; the formatter
follows the switch. It never changes the format of a line: converting fixed to free would be a
separate option, not part of this design.

Fixed format (and VARIABLE, whose program text has no right margin):

| Columns | What | Done |
|---|---|---|
| 1–6 | sequence area | kept by default; `--renumber[=STEP]` numbers the lines again (000010, 000020, ...; STEP is 10 by default). Only lines whose sequence area has digits are numbered, a line broken in two gets a number for each part, and lines without numbers stay without. |
| 7 | indicator | kept. Comment (`*`, `/`), debugging (`D`), continuation (`-`) and directive (`$`) lines are not reflowed. |
| 8–72 | areas A and B | laid out: division, section and paragraph headers, level numbers 01 and 77, FD and the like in area A (column 8); the rest in area B (column 12 or after). |
| 73– | identification area | kept, at the same columns. |

A line whose text would go past column 72 is broken between tokens, never inside a literal. A
literal which does not fit stays on its line, as it was. A line broken at column 72 continues in
area B with a blank sequence area.

Tokens are separated by one space, with none before `.`, `,`, `;`, `)`, `:` or after `(` or `:`;
tokens which were adjacent stay adjacent (`X"41"`, `A(1:2)`, `PIC $(3)9`).

Statements are laid out by the syntax tree: each statement on its own line, nested statements one
`--indent` further, and `ELSE`, `WHEN` and the scope terminators (`END-IF`, `END-EVALUATE`, ...)
aligned with their statement. Statements on one line are split, and a statement over several
lines is joined when it fits. A line split from one source line keeps its sequence and
identification areas on its first part; the others have a blank sequence area (numbered again
under `--renumber`) and no identification area. When lines are joined, the first line keeps its
areas.

Free format: no areas, and no columns to keep. Headers, data entries and statements begin at
column 1; nested statements are indented by `--indent`, and a line broken at the margin continues
one level deeper. There is no right margin unless `--width N` gives one. `$SET SOURCEFORMAT` and
`>>SOURCE FORMAT` switch the format within a file: each line is laid out in the format the parser
gave it, and the directive lines stay as they were.

## What is not touched

- Comment lines, and comments at the end of a line: they stay with the line they follow.
- The text inside EXEC blocks (see below).
- Literals, also continued ones, and the pseudo-text of COPY REPLACING and REPLACE.
- Compiler directive lines.
- A sentence with a continued literal, a comment line or another line kept as it was is laid out
  line by line.

## EXEC SQL and EXEC CICS

An EXEC block (`EXEC SQL`, `EXEC CICS`, and the other EXEC statements, to `END-EXEC`) has rules of
its own:

- The EXEC line begins at the indentation of the COBOL statement: area B plus nesting in fixed
  format, column 1 plus nesting in free format.
- The lines between move by the same number of columns as the first line, so their relative layout
  stays; a line with only `END-EXEC` is aligned with the EXEC line.
- Nothing inside the block changes: spacing, case (`--case` does not touch it), literals and host
  variables stay as written. A block on one line stays on one line, and a block is not broken at
  `--width`.
- In fixed format, if moving a block would put a line before column 8 or past column 72, every
  line of it stays at its column.
- A block with a continuation line, or in a sentence kept line by line, stays as it was.

## Encodings and widths

The file is read and written in its own encoding (`--encoding`, or that of the project).

- Columns are counted as the compiler counts them: a double-byte character of Shift_JIS or EUC
  takes two (`char_width_in_columns`), so the margins at 7 and 72 hold for DBCS text.
- DBCS literals, comments and names keep the bytes of their encoding; lines are broken and padded
  by columns, not by characters.
- A file whose text cannot be written back in its encoding (`encode_with` fails) is refused.

## Style options

Few at first, more later:

- `--indent N`: the columns of one level of nesting of statements (default 3). A statement
  continued after column 72 is indented one level more.
- `--case upper|lower|keep`: reserved words of the dialect in upper or lower case, or as written
  (default `keep`). User-defined names are never changed, nor literals, comments, identification
  areas, EXEC blocks or lines kept as they are.
- `--one-statement-per-line`: each statement on a line of its own (default on);
  `--no-one-statement-per-line` keeps the lines of the source.
- `--renumber[=STEP]`: as in the table above.
- `--width N`: the right margin of free format, in columns (none by default).
- `--check`: write nothing, print what would change, and fail if anything would.

## How it works

1. Parse the file without preprocessing. The tree keeps every token: comments, sequence numbers,
   whitespace and the end of each line.
2. Refuse if anything was not understood.
3. Walk the tree and lay out its tokens line by line, by the rules above: statements by their
   nesting, EXEC blocks by their own rules. The sequence, indicator and identification areas and
   comments are copied.
4. Parse the result and compare the two trees, node for node and token for token, ignoring
   whitespace, line ends, the sequence and identification areas and positions. A difference is a defect of the formatter: the file is not
   written, and the difference is reported.
5. Write the file, or with `--check` print the difference.

## Steps

1. This design.
2. Done. The command and the round trip: `cobaltite format` only writes the tokens back as they
   were, with the comparison of trees and the tests of idempotence, so that the checks exist
   before any rule.
3. Done. Fixed format: areas A and B, the sequence and identification areas, `--renumber`.
4. Done. Statements: the indentation of nested statements, one per line, breaking long lines.
5. Done. The case of reserved words.
6. Done. Free format, and `SOURCEFORMAT` switching within a file.
7. Done. Encodings: Shift_JIS and EUC samples with DBCS literals and comments.
8. Done. The layout of EXEC SQL and EXEC CICS, with rules of their own.

The tests of each step format the samples of the test suites (NIST, GnuCOBOL) and of the
Micro Focus manuals, and check both guarantees on each.
