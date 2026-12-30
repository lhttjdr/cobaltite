# Formatter: `cobaltite format` (design)

The design of `cobaltite format`, which changes only the layout of a source file.

Related: [lint](lint.md) · [json](json.md) · [ai-loop](../ai/ai-loop.md) · [all docs](../README.md)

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
  - characters which the encoding of the file cannot hold;
  - a tab behind a character x"00" (see [what is not touched](#what-is-not-touched)): the reader makes spaces
    of a tab, so the result would not have it;
  - x"00" from column 8 on which is in no literal and no comment: it is no COBOL.
- A copybook which is only a part of an entry or a statement is left as it is and named, which is no reason for the exit code 1 ([source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)).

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

Tokens are separated by one space, with none before `.`, `,`, `;`, `)` or after `(`;
tokens which were adjacent stay adjacent (`X"41"`, `A(1:2)`, `PIC $(3)9`, `:TAG:`), and a space before
a colon stays (`INTO :W`), as does one between a number and a comma with a digit right behind it
(`1 ,2`).

Statements are laid out by the syntax tree: each statement on its own line, nested statements one
`--indent` further, and `ELSE`, `WHEN` and the scope terminators (`END-IF`, `END-EVALUATE`, ...)
aligned with their statement. Statements on one line are split, and a statement over several
lines is joined when it fits. A line split from one source line keeps its sequence and
identification areas on its first part; the others have a blank sequence area (numbered again
under `--renumber`) and no identification area. When lines are joined, the first line keeps its
areas.

Free format: no areas, and no columns to keep. Headers, data entries and statements begin at
column 1; nested statements are indented by `--indent`, and a line broken at the margin continues
one level deeper. A line which would begin with `*`, `/` or `D` and a space begins at column 2, as
these make a comment or a debugging line in column 1. There is no right margin unless `--width N` gives one. `$SET SOURCEFORMAT` and
`>>SOURCE FORMAT` switch the format within a file: each line is laid out in the format the parser
gave it, and the directive lines stay as they were.

## What is not touched

- Comment lines, and comments at the end of a line: they stay with the line they follow.
- The text inside EXEC blocks (see below).
- Literals, also continued ones, and the pseudo-text of COPY REPLACING and REPLACE.
- Compiler directive lines.
- But for tabs with Micro Focus and GnuCOBOL, whose compilers read them as spaces: the formatter writes these spaces, in literals and comments too, so a literal which it moves keeps its value. For literals it tells the lines: `a tab in a literal becomes the spaces which the compiler reads for it`. Where a tab is meant, write `X"09"` first.
- Names of members, those behind `::`, also when the name is a reserved word: `--case` leaves `S::Close()`.
- Characters which a compiler does not take as text. They stay in the file as they are:
  - x"00" before the character which it escapes in a literal (`NULL-ESCAPE` of Micro Focus,
    GUID-4B78F3D5), and x"00" in a comment, in columns 1 to 7 or from column 73 on;
  - x"1A" which ends the source (`EOF-1A`, GUID-F58A04C3), and everything behind it;
  - a double-byte space, also with `NODBSPACE`, and a form feed, in comments and `EXEC` blocks and at the end of a line too.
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
- A block with a tab behind the first text of a line stays as it was, its tabs included, with Micro Focus and
  GnuCOBOL: a tab in a literal of `EXEC SQL` is still [asked for](input/procobol-options.md#procobol-tab) when the program runs.
  The sentence is laid out line by line.
- A block with a continuation line, or in a sentence kept line by line, stays as it was. If it begins
  on the line of another sentence, it gets a line of its own, at its column.

## Encodings and widths

The file is read and written in its own encoding (`--encoding`, or that of the project).

- Columns are counted as the reader counts them, so the margins at 7 and 72 hold for DBCS text:
  - bytes of the encoding of the source, UTF-8 included, for the dialects MF, IBM and GC and
    with Pro\*COBOL (`Dialect::counts_bytes`; pages in
    [input.md](input/README.md#the-encoding-of-the-source)): a katakana of half width takes two columns
    in EUC, § and × of Shift_JIS take two, é of UTF-8 two and あ three;
  - else as Koopa: two for a character of full width, one for one of half width
    (`char_width_in_columns`).
  - Tests: `columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes`,
    `columns_are_bytes_of_shift_jis_section_and_times_where_the_dialect_counts_bytes` and
    `columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`
    (apps/cobaltite-cli/tests/format.rs), also with Pro\*COBOL, where ILE then counts bytes too
    and does not alone; `the_command_with_a_project_counts_bytes_of_each_file` for the encoding
    of each file of a project.
- An encoding which is not known is refused, as the columns cannot be counted in its bytes (test
  `an_unknown_encoding_is_refused`).
- DBCS literals, comments and names keep the bytes of their encoding; lines are broken and padded
  by columns, not by characters.
- A file whose text cannot be written back in its encoding (`encode_with` fails) is refused.
- A character which the encoding has two codes for keeps the code of the file, as the two are two characters for Micro Focus (HRLHLHDBCS01S007 of Visual COBOL). In Shift_JIS (CP932) these are ≒ (X'8790' and X'81E0') and 纊 (X'ED40' and X'FA5C'), among others.
  - The reader records the code of each by its place; the result gets the codes in the same order, in literals and comments alike.
  - The formatter moves only spaces and line ends and changes the case of reserved words, so these characters stay in the same order. A result in which they are not (a defect of the formatter) is refused, as their codes would not be known.
  - Tests: `two_code_characters_of_shift_jis_keep_their_codes` and `two_code_characters_changed_by_the_result_are_refused` (apps/cobaltite-cli/tests/format.rs).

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
- `--width N`: the right margin of free format, in columns (none by default). The columns are
  counted as in fixed format: bytes of the encoding where the dialect counts bytes
  ([encodings and widths](#encodings-and-widths)).
- `--check`: write nothing, print what would change, and fail if anything would.
- `--project <dir>`: read each file with the settings of the project for it (`cobaltite.toml` and
  its overrides: dialect, format, encoding, SQL, copybook extensions), as `check` and `lint` do, but
  never preprocessed. Options which the project has settings for, such as `--dialect` or
  `--encoding`, cannot be given with it.

## How it works

1. Parse the file without preprocessing. The tree keeps every token: comments, sequence numbers,
   whitespace and the end of each line.
2. Refuse if anything was not understood.
3. Walk the tree and lay out its tokens line by line, by the rules above: statements by their
   nesting, EXEC blocks by their own rules. The sequence, indicator and identification areas and
   comments are copied.
4. Parse the result and compare the two trees, node for node and token for token, ignoring
   whitespace, line ends, the sequence and identification areas and positions. A difference is a defect of the formatter: the file is not
   written, and the difference is reported. Compared too, as the words of a tree do not show them:
   - the lines of EXEC blocks with the spaces inside them;
   - the case of every word but the reserved words which `--case` changes;
   - control characters and double-byte spaces, and that the tokens have all of the text.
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

## Validation on MF and Pro*COBOL code

The formatter was run on non-NIST code written for Micro Focus and Pro*COBOL.
**No defect is known**: every file that
parsed was formatted with the same syntax tree and formatted again to the same bytes, in every
variant (the default, `--renumber`, `--case upper`, `--case lower`). Every refusal was because the
parser could not parse the file (8 inline fragments which are not complete programs); those files
were left unchanged.

| Corpus | Files | Formatted, each variant | Refused, each variant | Idempotent, each variant |
|---|---:|---:|---:|---:|
| Generated Pro*COBOL programs (`parse_speed write-corpus`, 200 programs of about 120 lines, MF, shared copybooks, EXEC SQL) | 200 | 200 | 0 | 200/200 |
| Generated copybooks (`RECnn.cpy`, `ERRnn.cpy`) | 24 | 24 | 0 | 24/24 |
| Pro*COBOL samples of `apps/cobaltite-cli/tests/oracle`, with their options | 39 | 39 | 0 | 39/39 |
| MF samples of `crates/cobaltite-parser/tests` (11 free format, 6 fixed: 12 `.cbl`, 5 `.CPY`) | 17 | 17 | 0 | 17/17 |
| Complete programs in Rust string literals of `crates/cobaltite-interp/tests` and `crates/cobaltite-java/tests` (123 free, 7 fixed, unique) | 130 | 122 | 8 | 122/122 |

Each variant was run on a fresh copy and then again on the result: the second run changed 0 files
and the bytes stayed the same (1640 file × variant runs). The generated programs have no sequence
numbers and their reserved words are already upper case, so `--renumber` and `--case upper` give
the same bytes as the default; `--case lower` changes only reserved words (identifiers, literals,
EXEC SQL/CICS text and COPY REPLACING pseudo-text keep theirs). No sentence of the generated
programs fell back to line-by-line layout; the 4 `COPY ... REPLACING` statements of each program
stay as they are, as designed.

Refusals by reason, summed over the four variants:

| Reason | Count | Files |
|---|---:|---|
| The parser did not understand the text | 0 | — |
| Could not be parsed | 32 (8 × 4) | 8 inline fragments which are not complete programs (built by concatenation in the tests) |
| The result would not be the same program (formatter defect) | 0 | — |
| Encoding could not be written back | 0 | — |
| Renumbering passed 999999 | 0 | — |

The oracle sample `nls.cbl`, a Shift_JIS file, was formatted with `--encoding Shift_JIS`
(`--dialect ibm --sql oracle --encoding Shift_JIS`): exit 0, its bytes stay Shift_JIS, and a
second run changes nothing. EXEC SQL blocks of the generated programs keep their text (spacing,
case, host variables) and move as a whole with their statement; multi-line blocks inside `IF` or
inline `PERFORM` follow the rules above.

Two defects were found and fixed:

- A long expression with a group of tokens which cannot be broken (a subscript as `(WS-INDEX)`)
  broke at the wrong place or made the whole sentence fall back to line-by-line layout, losing the
  indentation of nested statements (`PERFORM` with `COMPUTE ... ON SIZE ERROR ...`). Groups of
  adjacent tokens which must stay together now move to the next line as a whole.
- A colon lost the space before it, so `INDEXED BY :TAG:-IX` became `INDEXED BY:TAG:-IX`, and all
  20 `RECnn.cpy` copybooks with `:TAG:` placeholders were refused as changed. A colon now keeps
  the spaces it had around it, and none when adjacent as in `A(1:2)`.

The checks of this section are the test `apps/cobaltite-cli/tests/format_corpus.rs`.
`cargo test -p cobaltite-cli --test format_corpus` formats a small corpus (20 generated programs,
their copybooks, some oracle and MF samples, and 40 extracted programs) in a few seconds and checks
the same properties. `cargo test -p cobaltite-cli --test format_corpus -- --ignored --nocapture`
formats the whole corpus of the table and checks every number of it, and that no file is refused
because the parser did not understand the text while only the 8 inline fragments are refused
because they cannot be parsed (about 12 seconds on a machine of 16 threads).

## Known limitations

- A file is formatted only if the parser understands all of it. Some Pro*COBOL SQL forms are not
  yet in the grammar (the FOR loops and the ORDER BY of a rule of a `MODEL` clause, for example), and
  such files are refused and left unchanged.
- A sentence with a continued literal, a comment line, or another line kept as it was is laid out
  line by line; nested statement indentation is then not computed from the syntax tree.
- EXEC blocks are never broken at `--width`, and in fixed format a block which cannot move
  without passing column 72 (or before column 8) stays at its columns.
