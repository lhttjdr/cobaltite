# Reading a source: characters and their places

The cases are in [cases/source-characters.tsv](cases/source-characters.tsv). What a user sees is in [the guide to the input](../docs/using/input/README.md).

## 1. Purpose and limits

- A source and its copybooks become tokens, each with the place it was read at, so that every message can name it.
- The page has what holds for x"00" in a line, for tabs and for names which COPY changes. The formatter reads the source in another way: [format-lint.md](format-lint.md).

## 2. Parts

| Part | Where |
| --- | --- |
| Characters which the reader leaves out or takes as another | `crates/cobaltite-cobol/src/sources/source_characters.rs` |
| Cutting and joining tokens with their places | `crates/cobaltite-core/src/data.rs` (`tokens`) |
| The codes of characters by their places | `crates/cobaltite-core/src/sources/source_bytes.rs` |
| REPLACE, REPLACING, PREFIXING, SUFFIXING and JOINING | `crates/cobaltite-parser/src/preprocessing/replacing.rs` |

## 3. Data and states

- A token has a text and at least one range of places. The ranges have as many places as the text has characters, so each part of it has a place wherever it is cut.
- Characters which were not read keep that rule: the words which COPY puts before and after a name (`tokens::put_around`) have, each character, the place of the first and of the last character of the name.

## 4. Steps

1. The file is split into lines.
2. x"00" which `NULL-ESCAPE` takes as an escape is left out, and told where no page says what it does. A line of which nothing is left gives no token but its end.
3. A tab becomes spaces up to its stop, in literals and comments too, where the compiler reads it so: Micro Focus by SOURCETABSTOP (HRCDRHCDIRCE), GnuCOBOL by the tab length or the tab stops of the project (`Tabs::PaddedAsTheProject`; cobc 3.2, measured). Each space has the place of its tab, so messages name the place in the file.
4. The areas of the line, the words, and then COPY and REPLACE, which cut and join the tokens.

## 5. Decisions

- A x"00" before the end of a line, a tab or a character which can be printed is told, with its line. A program which is to be executed is refused; `check`, `lint` and `analyze` warn and go on without the character; the warning of `analyze` is in `warnings` of the unit in the manifest.
- Characters which share a place have no code of their own in `SourceBytes::char_codes`, as only one of them was read there. So REPLACE compares them by their text.

- GnuCOBOL: the stops are every `--tab-length` columns, 8 without it, which is `-ftab-width` of cobc; `tab-width` is 8 in each of its 14 `-std`. Columns are bytes, and those of the line in the file: REPLACE and COPY REPLACING compare and put in the spaces as they were made there. `--tab-stops` has no counterpart in cobc: the tab goes to those stops by the same rule, since they already tell the columns of the line.
- IBM, ISO 1985 and the default dialect keep x"09", as [no page was found](../docs/evidence/README.md#tabs-in-a-source), and so does NetCOBOL by its manual. RM/COBOL, ACUCOBOL-GT and Hitachi keep it against theirs: a known limit (section 7). The formatter writes the spaces, for GnuCOBOL and Micro Focus alike, since a literal it moves would have other stops; it tells the lines of such literals. An EXEC block with a tab behind the first text of a line stays as it is ([format-lint.md](format-lint.md)).
- check, lint, the graph and the formatter read through the same step, `SourceCharacters`, called at two places: `cobol_tokens_with_codes` (cobaltite-parser) and `GrammarParser::source` (cobaltite-backend).

## 6. Refusals

| What | Where |
| --- | --- |
| x"00" before the end of a line, a tab or a character which can be printed, where the program is to be executed | step 2, `SourceCharacters` |

## 7. Known limits

- RM/COBOL, ACUCOBOL-GT and Hitachi: a tab is not made spaces yet (SRL-022 to SRL-024). The stops of RM/COBOL are not at one distance: 8, 12 and on to 72.
- A message about a character which PREFIXING, SUFFIXING or JOINING put there names the first or last column of the name in the copybook.
