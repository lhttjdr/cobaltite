# T1192, code review 1 (b3038e6fc plus the uncommitted diff): RETURN
Read: the whole diff since the merge base in Rust and Java, and every place that prints a statement or a value. Tried: the author's compiled readers of 16:35 (`cross`, `jc`; the checksums of the sources are those of rust-against-java.log) on 60000 random texts and on long and broken ones; `run` with the binary of main for point 1, whose lines the branch does not change. Nothing was built, no pool.

**State judged:** the hand-over of 16:39 (rows.rs 36681f3f, password.rs 42778d6e, CobolSql.java 7d2b4e9a; ~/.cobaltite/patches/T1192-wip.patch). All line numbers are of it. **The worktree was changed while I read** (rows.rs 8cccb65b, 447 lines, 16:57; password.rs and sql.rs of cobaltite-description 16:58; Java not yet): a new reader is being written there, which this verdict does not judge. It needs its own code review. What I saw of it by reading is under "The new reader".

## To correct
1. **A password is shown in a message (tried).** `crates/cobaltite-description/src/sql.rs:8749`, `CobolSql.java:19355`. `find_answer` asks only `in_values(&s.text)`, not `in_used_values` and `in_marked_values` with the text which is executed, as the record does (sql.rs:3131 to 3140). PREPARE of `SET ENCRYPTION PASSWORD = ?`, EXECUTE S1 USING :DT, an answer with `with = { DT = "other" }`:
   `the description of the input has no answer with :DT = Secret9 for EXECUTE S1 USING :DT, which is SET ENCRYPTION PASSWORD = ?`. The same with `ALTER USER U IDENTIFIED BY :A` of Pro*COBOL.
   Of the same kind, by reading, in the record (`run --json`, `sql`, desktop):
   - a) a text known only in part: `!partial` at sql.rs:3132 and 3137 (Java 8063, 8067) leaves all values of USING as they are. The design says that in doubt they are hidden.
   - b) values by a descriptor or an SQLDA (`ansi_values`, `oracle_values`): `s.uses` is empty, so neither function is asked; the names are those of the place-holders (`:A`, `?1`).
   One function for "the values as they are shown", used by the record and by the message, in Rust and in Java. Rows: the message with `with`, a), b); run and Java.
   Cause: reader. The line "every output with the text of a statement asks" looked for texts, not for values.
2. **Rust and Java are not equal (tried).** 193 of 60000 random texts differ, 188 of them with U+0085 (NEL, the line end of EBCDIC sources). `isBlank` (CobolSql.java) does not take it for a space, Rust does. Java shows `PASSWORD<NEL>= 'Secret9'`, `IDENTIFIED BY<NEL>Secret9`, `PASSWORD =<NEL>Secret9` and `ENCRYPT<NEL>(B, 'Secret9')`; Rust hides each. The other 5:
   - `quotedAt` looks at `char`, not at code points, and `isLetterOrDigit` does not have ① (Rust `is_alphanumeric` does): another prefix before q'[;
   - `is_only_quotes` trims in Rust and looks at each character in Java: `' '` between quotes differs.
   Add U+0085, a character outside the BMP and ① to combinations.rs. Cause: claim ("show the same").
3. **Time and memory (tried; the machine had a load of 14, about 1 s of each time is the start).** A statement is read again at each execution and for each output.

   | Text | Size | Time | Where in rows.rs |
   | --- | --- | --- | --- |
   | `SELECT A,A,...  WHERE PASSWORD = 'x'` | 40 KB, 80 KB | 8 s, 31 s | 418 and 336: `is_column` for every word, and each looks for SET in the whole text |
   | the same with `IN (1,1,...)` | 40 KB, 80 KB | 11 s, 35 s | the same |
   | `A+A+...` | 40 KB, 80 KB | 8 s, 28 s | 485: `joined` begins anew at each word |
   | `F('a')+F('a')+...` | 70 KB, 140 KB | 6 s, 19 s | 489: `joined_to` stays where it is if there is a parenthesis |
   | `/*/*/*...` not closed | 200 KB | over 40 s | 117: each step looks for `*/` to the end |
   | `SET @A2 = @A3; SET @A1 = @A2; ...` | 19 KB, 40 KB | 5 s, 18 s | 246: one pass for each variable |
   | `[SELECT PASSWORD ` 20 and 24 times | 340, 408 bytes | 6 s, over 25 s | 244, 286, 323: `of`, `is_plain`, `has_clause` and `places` call each other twice for each level |
   | `[` 20000 times and EXEC | 20 KB | killed after 31 s | 487: `read` in `read`, each level with a copy of the places |

   1 MB of the first kind does not end in a usable time. Java has the same structure; it was not timed. Wanted: SET looked for once and `is_column` only for a word of the rows; `joined` not begun again within what it has read; `*/` looked for once; the answer of `has_clause` kept for each literal; a limit for the depth, below which the literal is hidden whole ("in doubt hidden"). A test with 1 MB of each kind and a limit of time, in both languages. Cause: a new kind, see below.
4. **Self-check, two samples, both not true.** "every output ... asks" (point 1) and "Rust and Java ... show the same" (point 2). Also raw `s.text` in messages: sql.rs:4872, 4876, 4879 and 5038, variables.rs:73, CobolSql.java:10323, 10326, 10329, 10502, 18890. They are of FETCH and CLOSE, which hold no literal, so nothing is shown today; use `short` and `shortly` there, so that the sentence of the design holds.
5. Small: rows.txt line 2 names `SECRET_ROWS`, which does not exist (`SecretRows.ROWS`).

## The new reader (16:58, unfinished, read once, not run)
- Point 1 is still there: sql.rs:8749 asks only `in_values`; `in_statement_with` hides more of the text, not the values.
- Point 2: Java is still the old one; `isBlank`, `quotedAt` and the test data are to be corrected in the new one too.
- Point 3: `comment_end` is the same. `is_column` is asked only for a clause, `joined` is gone and `[` is not read into: the first four rows and the last look solved, to be measured. Nesting looks worse: `is_open` asks `has_clause` for each literal, for all together and for all joined with a space, and `has_clause` asks `is_open` again, so up to three times for each level.
- The logs (rust-against-java, controls, review-texts) and the lines of T1192-code.tsv are of the old reader and have to be made anew.

## Doubt, no return by itself
- cobaltite-semantics syntax.rs:581: a token which is not in the whole statement (COPY, REPLACE) is read alone, so `'U'; 'p'` of OPENROWSET would be shown. I found no program for it. Show one which hides it, or say why there is none.

## Holds
- What is executed or sent is not changed: the diff changes only `shown`, messages and comments; `s.text`, `last_statement` and the text for the database stay.
- No panic of Rust or Java on the 60000 texts (UTF-8 of 2 to 4 bytes, U+FFFC, open quotes, brackets, comments). Shift_JIS: the readers get decoded text only.
- unknown, format, ir, graph, Java comments, COPY INTO, lint SQL008, index, desktop and LSP ask the reader or have no text (by reading).
- Expectations of older tests: three changed, each with its reason in reply-3 (the user's name joined beside a password).
- rows.rs: no dead function. Doubled: `runs` counts arguments by itself, which `read` does with `Call` too; `upper` and `is_mark` are written anew in most functions (one small type for text and pieces saves them); `with_places_hidden` is `hidden`. No return for it.

## Proposed for cases.md
- Text readers: 1 MB of each repeated part (list, joined words, functions, open comment, open bracket), and nesting 30 deep, with a limit of time.
- Hidden values: every message with the VALUE of a host variable, not only with the text; by USING, descriptor and SQLDA; text known in part.
- Rust and Java: U+0085, U+00A0, characters outside the BMP, ①.
