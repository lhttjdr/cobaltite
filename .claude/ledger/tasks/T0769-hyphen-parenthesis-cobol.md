---
id: T0769
title: COBOL - A-(B + 1) without a colon before it is refused with "A- is not defined"
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 7
progress: 80
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0766]
claims: [separation.rs and what splits words after COPY and REPLACE]
commits: []
---

## Brief

Valid in every dialect: `X(A-(B + 1):1)`, `X(1:A-(B))`, COMPUTE with `A-(B)`. A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68); cobc 3.2 takes them. Placeholders of COPY REPLACING and REPLACE, such as `A-(TAG)-X`, must still be matched: once replacing is done (or there is none), no placeholder is left, so the hyphen can be the minus there. Tests in run, Java and semantics, with and without COPY REPLACING, free and fixed format, continuation lines; golden full and NIST samples in the round.

## Time

- 2026-12-26 21:05 → 21:12 procobol-engineer

## Log

- 2026-12-26 21:03 pm: created from the review of T0766.
- 2026-12-26 21:12 procobol-engineer: code, tests and docs written, nothing compiled or run.

## Result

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
