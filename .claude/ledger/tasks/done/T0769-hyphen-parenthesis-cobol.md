---
id: T0769
title: COBOL - A-(B + 1) without a colon before it is refused with "A- is not defined"
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 35
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0766]
claims: [separation.rs and what splits words after COPY and REPLACE]
commits: [51d8efcdb]
---

## Brief

Valid in every dialect: `X(A-(B + 1):1)`, `X(1:A-(B))`, COMPUTE with `A-(B)`. A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68); cobc 3.2 takes them. Placeholders of COPY REPLACING and REPLACE, such as `A-(TAG)-X`, must still be matched: once replacing is done (or there is none), no placeholder is left, so the hyphen can be the minus there. Tests in run, Java and semantics, with and without COPY REPLACING, free and fixed format, continuation lines; golden full and NIST samples in the round.

## Time

- 2026-12-26 21:05 → 21:12 procobol-engineer
- 2026-12-27 00:32 → 00:37 procobol-engineer (the reading of 2026-12-26 after 21:17 is not counted: its end is not known)
- 2026-12-27 00:39 → 00:42 procobol-engineer

- 2026-12-27 00:46 → 02:43 procobol-engineer (20 min, share of one session, set by the pm)

## Log

- 2026-12-26 21:03 pm: created from the review of T0766.
- 2026-12-26 21:12 procobol-engineer: code, tests and docs written, nothing compiled or run.
- 2026-12-27 00:37 procobol-engineer: the four review points written, T0769.patch refreshed, T0776.patch made again on it with the same changes. Nothing compiled or run.
- 2026-12-27 00:42 procobol-engineer: second review, both refusals written; T0769.patch refreshed, T0776.patch applies unchanged. Nothing compiled or run.
- 2026-12-27 02:42 procobol-engineer: one commit 51d8efcdb for T0752 T0737 T0711 T0757 T0765 T0766 T0769 T0776: only the whole tree was tested, not each task alone. Unit suites 173 binaries, golden full 3/3, NIST samples (run, Java), check 0 warnings (with the feature oracle too). Oracle at both sets: whole suite, then 14 affected tests again after the last fix. after the review: two tests of the cursor name; rows for a FETCH without INTO: "the database has rows" with a database, and refused also where the rows are those of the answer to OPEN (was silent).

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

After the review:

1. `SqlComments`: `--` right after a word starts a comment (`:N--(key)`, `:N--:X`, `COL--note`), up to the end of its line. `:A--B` stays one name. So does a name of COBOL without a colon, where the grammar has one (`has_cobol_name_after`, by the first word of the statement): VAR, a descriptor, INTO of a query, FETCH, DESCRIBE and PREPARE outside a block, and all of WHENEVER and INCLUDE. The lowering (run and Java) refuses a text for the database which still has `--` outside a literal and a host variable with its colon; FETCH, DESCRIBE, PREPARE, OPEN and EXECUTE of a prepared statement send none. The scan of columns 72/73 in cobaltite-rules follows the same rule.
2. `may_have_placeholders` counts REPLACE only outside EXEC SQL.
3. Tests: `replacing_compares_words_with_their_last_hyphen_hrlhlhcomp02`, backend `a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02`, `hyphens_before_parentheses_stay`, `a_picture_with_a_hyphen_before_a_parenthesis`.
4. Message for an unfilled `(TAG)` (cobaltite-core, placeholders.rs), in "not understood", "is not defined" and "Incomplete parse"; user guide docs/using/input/README.md "Placeholders" (en, zh, ja), whose example a test runs.

- Changed for existing programs: `COL--note` was sent to the database with `--`, which cut off the following lines without a message; now it is a comment. `SELECT ... INTO A--B` without a colon is refused, and so is `SELECT A INTO NAME--note`, outside a block. A cursor or prepared statement whose name has `--` (`C--R`) is cut at the comment, and refused.
- SQL tests: `two_hyphens_after_a_word_start_a_comment_2_2_6`, `two_hyphens_inside_the_name_of_a_host_variable_2_2_6` (run and Java); at Oracle in `a_range_of_host_variables_plsql_example_12_28`, where the condition after the comment leaves a row out.
- To run besides the list below: `-p cobaltite-cobol -p cobaltite-rules -p cobaltite-ir`, and `-p cobaltite-cli --test format`.

Before the review:


Patch `C:/Users/lhttjdr/.cobaltite/patches/T0769.patch`, on bb79e92c7 + T0752 + T0757 + T0765 + T0766 (the five give the worktree exactly).

- `EndingHyphens` (separation.rs of cobaltite-core), a source after COPY REPLACING and REPLACE: takes the hyphens at the end of a word off it before `(` and `:`. In the token chains of cobaltite-parser, cobaltite-backend and cobaltite-grammars.
- `word` is again as on main, without the rules of T0757 and T0766: the words which COPY and REPLACE compare keep the hyphen. cobc 3.2 does so too (`cobc -E`): `==WS-==` matches in `WS-(TAG)-Y`, `==AA==` not in `AA-(B)`. The theoretical case of the review of T0766 is gone with it.
- `A-(B)-D` is one word only where a placeholder can be left (`Parse::with_placeholders`): a copybook by itself, and a program with the word REPLACE which is not preprocessed. Else two minus signs. An incremental parse keeps nothing over a change of this.
- SQL: `:A-(B)` and `:A-:B:C` are taken, run and Java. Their refusal, its message (resolve.rs) and its paragraph in sql.md are removed.
- Changed for existing programs: a placeholder `WS-(TAG)-X` which no REPLACING fills in, left in a preprocessed program, was taken as a name and is now an error, as a word cannot have parentheses.
- Docs: docs/dialects/compatibility/execution.md and docs/using/input/sql.md (en, zh, ja).
- Values measured with cobc 3.2 -std=ibm: ABC, C, ABCD, 4, 3, Y in free format cases; 5, 4, 5 for the fixed one with COPY REPLACING and a continuation line.

To run in the round:

1. `cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-grammars -p cobaltite-parser -p cobaltite-backend -p cobaltite-semantics -p cobaltite-description -p cobaltite-interp -p cobaltite-java`
2. Golden full and the NIST samples, once for T0757, T0766 and T0769: the tokens change.
3. `tools/oracle-test.sh`, both databases: `a_range_of_host_variables_plsql_example_12_28`.

## Notes for others

- By reading: `word` of CICS.kg takes a hyphen at the end of a word, so `LENGTH(A-(B))` or `LENGTH(A- (B))` in EXEC CICS may still have the name `A-`. Not checked, not changed.
- 2026-12-26 21:13 pm: review started; T0757, T0766 and T0769 are merged as one.

### Review

2026-12-26 21:16 cobaltite-reviewer, T0769.patch of 21:12, by reading; the fixed-format test program run with cobc 3.2 only. **RETURN**, for points 1 to 3.

1. **A comment of SQL right after a host variable becomes two minus signs** (separation.rs, `EndingHyphens`). `SqlComments` comes before it and looks for hyphens which are tokens of their own, but `word` keeps both in `N--`. Case:
   - `WHERE K = :N--(key)`, next line `AND D = 1`. On main it is refused, `N--` is not defined. Now it is N - -(key).
   - The text of the statement has its line ends as blanks (`text_of`), so a database gets `:1--(key) AND D = 1` and takes all from `--` on for a comment: the condition on D is lost without a message. The same with `:N--:X`, and in a block of PL/SQL.
   - Way out: in EXEC SQL a word which ends with two hyphens before `(` or `:` ends before them, and `SqlComments` starts the comment there. Test: the statement text of this case, as in `ansi_comments_in_sql` (crates/cobaltite-parser/tests/issues.rs). `:A--B` stays one word (docs/using/input/procobol-options.md).
2. **The function REPLACE of SQL counts as the statement REPLACE** (grammars base.rs, `may_have_placeholders`): any token REPLACE. A program with `EXEC SQL SELECT REPLACE(A, 'x', 'y') ...` or CREATE OR REPLACE, read without `--preprocess`, still has `COMPUTE C = A-(B)-D` as one word, and is refused as on main, though valid. Way out: only a REPLACE outside of EXEC, or one followed by `==`, LEADING, TRAILING, ALSO, LAST or OFF. With a test.
3. **Claims and paths without a test**:
   - docs/dialects/compatibility/execution.md: `==WS-==` matches in `WS-(TAG)-X`, `==A==` does not match in `A-(B)`. The unit test shows only that `word` keeps the hyphen; no test replaces.
   - the chain of cobaltite-backend (parser.rs) has its own EndingHyphens and `with_placeholders`, and no test: one with a program and one with a copybook.
   - `cobaltite format`: `A-(B)-D` stays as written, in a program and in a copybook.
   - PICTURE: `PIC B-(3)9` has a word with a hyphen before a parenthesis. cobc shows [  -42] for -42; by reading it stays right.

Right as read:
- Positions: `subtoken` keeps the place, the tags and the COPY chain (`replaced`), and the hyphens become separators. The look at the next token is after both Replacing stages, so a filled-in placeholder is seen as the word it became.
- Continuation: a hyphen at the end of a line is split by `word` already. The fixed-format test program shows 5, 4, 5 with cobc 3.2 -std=ibm, as the test expects.
- Literals are no WORD tokens; comments of COBOL and directives are not split; a picture takes every token up to a blank; COPY and REPLACE statements are parsed from the tokens before this stage.
- Formatter: tokens next to each other get no blank and no line break around `-`, so `A-(B)` stays, and names keep their case. It parses without preprocessing, so point 2 concerns it, but not its text.
- Incremental parse: a change of `placeholders` drops what was kept. Check without `--preprocess`, graph export and linter use the chain of cobaltite-parser.
- Newly refused: only `WS-(TAG)-X` left in a preprocessed program, or in a program without REPLACE, which no compiler takes. Doubt: a whole program which others copy with REPLACING, checked by itself, is one of these; before it was read.
- Docs in en, zh and ja agree; the paragraph of sql.md is gone in all three.
- Open: the word of CICS.kg, as the author says.
- 2026-12-26 21:17 pm: review RETURN (-- in SQL can hide a condition); sent to the author.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.
- 2026-12-27 00:37 pm: review started.

### Review, second round

2026-12-27 00:39 cobaltite-reviewer, T0769.patch of 00:36, by reading only. **RETURN**, for two wrong refusals. Points 1 to 3 of the first round are done; no wrong result found any more.

1. **A comment right after a PL/SQL variable in INTO is refused** (sql_comments.rs, `is_in_host_name`). `in_into` does not look whether the statement is a block, though a block has no host variables without a colon (semantics embedded.rs, `bareHostParameterSpecification`). Case, valid: `EXECUTE BEGIN SELECT A INTO V--note`, next line `FROM T; ...`; the same with FETCH C INTO and RETURNING INTO. `V--note` stays whole and `has_line_comment` refuses it, with a message about host variables. Also `INSERT ALL INTO T--note` and `LOG ERRORS INTO E--note`, whose INTO has a table. Way out: only the INTO of a statement outside a block, not after ALL, ERRORS or a further INTO of INSERT ALL. Tests: the block, and INSERT ALL.
2. **Names of COBOL without a colon, other than in INTO, WHENEVER and INCLUDE, are cut** at `--`: `EXEC SQL VAR BUF--X IS STRING(5) END-EXEC` (`varStatement`) and `USING DESCRIPTOR SEL--DSC`. On main they are taken; now all after `BUF` is a comment to the end of the line, END-EXEC with it, so the text after it is misread as well. `DESCRIBE ... INTO SEL--DSC` stays whole but is refused by `has_line_comment`, though no database gets that name. Such names are valid and rare. Way out: VAR with WHENEVER and INCLUDE, a word after DESCRIPTOR as after INTO, and no `has_line_comment` for a descriptor name. A test for VAR and one for a descriptor.

Right as read:
- `:N--(key)`, `:N--:X`, `:N-- key`, `:N--` at a line end, `:G.N---(key)`, `COL--note`: comments to the line end, the next line stays. `:A--B` and `:A--1` stay names.
- Literals and quoted names are tokens of their own; `/* */`, `/*+ */` and `--+` are taken before the new rule; `5--3` is 5 and a comment, as in SQL. Pro*COBOL refuses q'[...]' (docs/using/input/sql.md). A last line without a line end ends the comment.
- `has_line_comment` also looks at the query of a cursor at OPEN. It is in the lowering, which run and Java share. `INTO A--B` is refused with a clear message, tested.
- `may_have_placeholders`, the message for a placeholder, the formatter, backend, picture and REPLACING tests are what was asked for.
- 2026-12-27 00:39 pm: second review RETURN, two wrong refusals; sent to the author.
- 2026-12-27 00:42 pm: third look started.

### Review, third look (2026-12-27 00:43, by reading): PASS

Only the change since the second round. Nothing compiled or run.

- Both points of the second round are done, with tests: a comment after a PL/SQL variable of INTO, INSERT ALL and LOG ERRORS is taken; VAR, descriptors and DESCRIBE INTO keep their `--`.
- No text with `--` reaches the database through the statements now left out of the check. EXECUTE IMMEDIATE is another node and is still checked. OPEN sends the query of its cursor, which is checked, and has no `FOR` query. PREPARE FROM takes a host variable or a literal, whose text is the program's own. FETCH, DESCRIBE and EXECUTE of a prepared statement send no text of their own.
- A cursor `C--R`: no wrong result found. `DECLARE C--R CURSOR FOR ...` on one line is refused; so are `C` and `C--R` in one program (declared twice).
- It is not always refused when lowered. With `DECLARE C--R` alone on its line the cursor is `C` and works as such. `FETCH C--R INTO :A` then loses its INTO and is refused only at run time, after the row is fetched (sql.rs, "has rows, but this statement does not get any"; the same in CobolSql.java). A lost USING of OPEN or EXECUTE is refused as well (sql.rs 2440 and 2501, to_database.rs 444).
- Not blocking: with a database that message for FETCH speaks of "line 0 of the description of the input", which misleads. No test has a cursor or statement name with `--`; one for `DECLARE C--R CURSOR FOR` and one for the FETCH would pin what the notes above say.
- 2026-12-27 00:44 pm: third look PASS; waits for the EC2 round. In the round: tests for a cursor name with -- (DECLARE on one line: refused; FETCH C--R INTO: refused at run time) and the misleading FETCH message with a real database.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### Review, the delta 33936d570..51d8efcdb (2026-12-27 02:45, by reading): PASS

Nothing compiled or run.
FETCH without INTO is refused alike in Rust and Java, tested at its place with rows from OPEN, with an answer of FETCH and with a database. Not blocking: with a cursor of no rows (`rows = []`) the message still says "has rows" (sql.rs 3571, CobolSql.java 7418), where main gave NOT FOUND; no test has it, and the docs do not state the refusal.
