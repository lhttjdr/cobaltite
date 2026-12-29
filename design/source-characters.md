# Reading a source: characters and their places

The cases are in [cases/source-characters.tsv](cases/source-characters.tsv). What a user sees is in [the guide to the input](../docs/using/input/README.md).

## 1. Purpose and limits

- A source and its copybooks become tokens, each with the place it was read at, so that every message can name it.
- The page has what holds for x"00" in a line and for names which COPY changes. The formatter reads the source in another way: [format-lint.md](format-lint.md).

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
3. The areas of the line, the words, and then COPY and REPLACE, which cut and join the tokens.

## 5. Decisions

- A x"00" before the end of a line, a tab or a character which can be printed is told, with its line. A program which is to be executed is refused; `check`, `lint` and `analyze` warn and go on without the character; the warning of `analyze` is in `warnings` of the unit in the manifest.
- Characters which share a place have no code of their own in `SourceBytes::char_codes`, as only one of them was read there. So REPLACE compares them by their text.

## 6. Refusals

| What | Where |
| --- | --- |
| x"00" before the end of a line, a tab or a character which can be printed, where the program is to be executed | step 2, `SourceCharacters` |

## 7. Known limits

- A message about a character which PREFIXING, SUFFIXING or JOINING put there names the first or last column of the name in the copybook.
