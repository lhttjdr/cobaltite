---
id: T0975
title: Formatter: member names after ::, text of EXEC blocks, x"00" in literals and text behind x"1A" are kept
short: 格式化工具改变程序含义的 4 处
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0996-on-293
branch: t0996-on-293
depends: [T0903]
claims: [crates/cobaltite-format, design/cases/format-lint.tsv]
progress: 100
batch: 294
---

## Brief

Rows FML-020, 021, 023, 029, 030 of design/cases/format-lint.tsv (branch t0903-audit-format-lint, 543f23736): cobaltite format silently changes a program. Expected results are in the rows; details in tasks/T0903 (Defects). Each gets a test which runs the program before and after.

## Cases

Existing check: `shape` of the tree before and after. Its gaps: spaces are left out everywhere (EXEC), --case folds every word, and what the reader takes away before the parser is in neither tree.

| Case | Expected | Source |
| --- | --- | --- |
| EXEC SQL, CICS, HTML behind an accepted sentence on its line, with a comment line inside; with --width 40; two EXEC in the line; END-EXEC followed by another sentence | the text of each line of the block is the same, spaces included | formatter.md, EXEC |
| `S::Close()`, `S::Length`, `type System.IO.File::Delete`, `::` at the end of a line and the member on the next, NAME OF X::Length; upper and lower | member name as written, keywords changed | formatter.md; 6xX_eDqbHyb7NUoFcytpIg (VC 11.0 en) |
| x"00" before x"01", x"1A", x"00", a printable character; NONULL-ESCAPE; from $SET and from outside | the bytes stay; run gives the same, or the same refusal | GUID-4B78F3D5 (VC 11.0 ja) |
| x"00" before a tab, which the reader makes spaces | refused, says the line | the same |
| x"00" outside a literal | bytes stay, or refused | the same |
| x"1A" with EOF-1A behind the last sentence, alone on its line, at the end of the file, escaped before it; with NOEOF-1A; platform not known | what is behind it stays, byte for byte | GUID-F58A04C3 (VC 11.0 ja) |
| double-byte space with CONVSPACE NODBSPACE in a literal and between words | stays | HRCDRHCDIR26 (VC 11.0 ja) |
| a result with other spaces in EXEC, another case of a name, a lost control character | not written, the message says so | rule of the PM |
| run, compiled, Java | the program after it is the same source: run before and after is enough | |
| second formatting | same bytes | formatter.md |

## Log

- 2026-12-29 05:49 Code, tests, docs (en, zh, ja), table and page are written; nothing is built, tested or committed, as no machine is up. Changed: apps/cobaltite-cli/src/format.rs, crates/cobaltite-parser (parse_as_written), crates/cobaltite-cobol/src/sources/source_characters.rs, one field in crates/cobaltite-grammars/src/dialects.rs. A file with x"00" before a tab is now refused; it was written without the x"00" before. Progress 70 %: build, tests, format_corpus, precheck are left.
- 2026-12-29 06:15 Main (3f53c385f) merged as a7705ad2c. Built and tested alone: format 48, format_corpus, format_encoding, parser micro_focus 23, cobol, grammars, design_cases, manual_pages, docs_contents: all passed. Commit 2a079697e.
- 2026-12-29 06:49 review points 1 to 10 written, uncommitted, not built or tested: waits for a machine. Copy: /tmp/claude-1000/s/124976812947/scratchpad/t0976/review1.patch
- 2026-12-29 12:48 PM: closed, in main with 832f1be6c, 50e726f71.

## Time

- 2026-12-29 05:43 → 05:49 runtime-engineer (written, not built)
- 2026-12-29 06:02 → 06:15 runtime-engineer

## Result

Commit 2a079697e in t0903-audit-format-lint, on main 3f53c385f.

## Notes for others

## Review 1 (RETURN)

T0903 / T0975 / T0976, tip 4175764ae against 3f53c385f: **RETURN** (2 must-fix, 4 should-fix, 4 minor)

I reviewed the commit, not the worktree. The worktree now has uncommitted edits in 9 files (rules/sql.rs, file.rs, mod.rs, docs and others). Nothing was built. "Run" below means main's binary; every statement about the branch comes from reading.

**Must fix**

1. `apps/cobaltite-cli/src/format.rs:618`, `:1133`, `:1200` against `:286-289`: valid Japanese sources are now refused.
   - Input (Shift_JIS or UTF-8): `DISPLAY "A" *> 注記` with a trailing U+3000, or an EXEC line that ends in U+3000.
   - The layout still uses `trim_end()`, which drops U+3000. The new `unusual()` comparison counts it, so the whole file is refused as "this is a defect of the formatter". A form feed at the end of a `*>` comment behaves the same.
   - Run: main formats both U+3000 files and silently drops the character. Branch: by reading.
   - Fix: trim only space and tab in these three places, and in the `trim_end()` of `shape_into` (:1650). FML-086 covers only a U+3000 inside a literal, so add rows for the end of a comment, the end of an EXEC line, and between words.

2. `crates/cobaltite-lint/src/rules/sql.rs`, `SqlWalk::statement`: the action of WHENEVER is read from `exec.tokens()`, which includes sequence numbers and comment lines.
   - Input: `000700 EXEC SQL WHENEVER SQLERROR` / `000800     GOTO ERR END-EXEC.`, or a comment line between the two.
   - The action becomes `000800` or `*`. Every later SQL statement without its own test is then reported by SQL005, and now in the following programs of the file too.
   - Run on main: both forms give the wrong finding, and the same source without numbers and comment gives none. The branch rewrote this code and kept the fault.
   - `tests_sqlcode` reads its text the same way, so a comment containing "SQLCODE" inside a condition counts as a test. Use `text_of` in both. `cases.md` already has this rule ("text_of, never from all_text").

**Should fix**

3. `sql.rs`, `tests_sqlcode`: a condition-name of SQLCODE is not seen as a test.
   - Input: `01 SQLCODE PIC S9(9) COMP-5. 88 SQL-OK VALUE 0.`, then a DELETE and `IF NOT SQL-OK ...`. SQL005 reports the DELETE.
   - Run on main; unchanged on the branch by reading. It was there before this branch, but it is the same kind of false hit T0976 is about, and FIL001 accepts condition-names (FML-066). There is no row for it.

4. `uses.rs:228`, `:874`, `:937`, `calls.rs:1022` and `resolve.rs:380` change `check`, `uses` and the data flow, but the only tests are lint tests.
   - START of a thread: STATUS, RETURNING and IDENTIFIED change from read to write. Main's `uses` shows "used: 9" for S and H.
   - A called CICS program without USING: its parameters become unknown, so the caller's arguments count as read and written.
   - ORACA flags are read at each SQL statement.
   - ASSIGN TO DYNAMIC names an item in every dialect that takes the word.
   - Needed: one test on the uses or data flow output for each. Also a sentence in docs/using on the CAL002 change, which `check` shows too; the CAL002 row of lint.md is unchanged.
   - For `run` I found no change with DYNAMIC: main executes it for MF only and stops for no dialect, GC, ACU, RM, FUJITSU and HITACHI. By reading, `cobaltite-ir` decides the file name through `assigned.rs`, which the branch does not touch.

5. `rules/mod.rs:183`, `falls_out`: `(first..last).contains(&p)` does not cover the paragraphs of the last section of a THRU.
   - Input: `PERFORM P1. PERFORM A-S THRU B-S.`, with P1 and P2 in B-S. P1 falls into P2 only inside the THRU, yet FLW004 reports it. That contradicts lint.md and the design page.
   - By reading; main reports it too. `PERFORM B-S` alone has the same effect: decide it and write it down.

6. `design/cases/format-lint.tsv`: `ok` rows that claim more than their test does (by reading).
   - FML-013: names `>>IF` and the DATA DIVISION. `kept_lines_run_the_same` has only `$IF` inside a statement, and its doc comment claims `>>IF` too.
   - FML-017: "tabs before and in literals". Only a tab inside a literal is tested.
   - FML-080: names CHANNEL and INPUTMSG. Only `TRANSID` with `COMMAREA` is tested.

   Extend the tests, or split the rows as `no-test`.

**Minor**

7. `rules/cics.rs`, `can_fail`: `RETURN IMMEDIATE` is treated as having no condition. The INVREQ list of RETURN (SC34-7402-00, RESP2 2) names IMMEDIATE beside CHANNEL and COMMAREA. Add it to the code and to lint.md in all three languages.

8. `rules/cics.rs`, `NO_CONDITION`: POP is still in the list, but POP HANDLE has INVREQ, whose default action ends the task (same manual). T0903 defect 17 named it. FML-080 dropped it without a word, so give it a row or a reason.

9. `calls.rs:1024`: the translator gives exactly two parameters, but the branch makes them unknown. `CALL 'U' USING E C D` is therefore no longer reported by CAL002. State this as a limit in the design page.

10. The T0975 case "x"00" outside a literal: bytes stay, or refused" has no row and no test.

**Checked, nothing found**
- `::` member names, the x"00" and x"1A" paths, column 1 of free format, and commas between numbers.
- MET001, FLW006, SQL003 in PL/SQL, and WHENEVER across programs apart from finding 2.
- The changed en, zh and ja passages say the same, hold conclusions only and have no task ids.

**Proposed lines for `cases.md`**
- "A new comparison that counts characters: every place that trims (end of a comment, end of an EXEC line) with U+3000 and a form feed."
- "A rule on a range of procedures: a THRU whose last name is a section with paragraphs."

Test inputs are in /tmp/claude-1000/s/124976812947/scratchpad/t0903rev/: `wide1.cbl`, `ex.cbl` (already formatted in place, U+3000 gone), `w.cbl`, `w2.cbl`, `c88.cbl`, `perf.cbl`, `thr.cbl`, `cg.cbl`.

## State on 2026-12-29 09:30

T0903, T0975, T0976 and T0996 are one commit, 832f1be6c on 6392beb6e, in ../koopa-rs-t0996-on-293. precheck ok.

## Review of 832f1be6c answered: 2026-12-29 10:22

Commit 50e726f71 on 832f1be6c, in ../koopa-rs-t0996-on-293.

- T0976: WITH TEST AFTER only tests behind what the PERFORM executes (SQL005, FIL001; in line and of paragraphs): FML-102, 103. Whole names outside literals: FML-104. FLW004 says "end of the program" for the last paragraph: FML-106.
- T0975: lines of an EXEC block and lines which begin with `$` stay out of column 1 in free format: FML-105.
- T0996: design/source-characters.md section 5 and the comment of the test say what the test asserts. Not based on T0999: with it, `analyze` tells the warning, and the sentence can say so.
- Tests on the pool: `-p cobaltite-lint`, `-p cobaltite-cli --test format --test format_corpus --test format_encoding --test line_endings --test lint --test lint_cics --test lint_file --test lint_names --test lint_scope`, `-p cobaltite-rules --test design_cases --test docs_contents --test manual_pages`, `-p cobaltite-core -p cobaltite-cobol -p cobaltite-parser`: 58 result lines, 720 passed, 1 failed, which was a wrong expectation in the new test of FML-105. Corrected: `--test format` 57 of 57. `cargo check --workspace --tests`: no warnings. Golden full: not run, comes with the batch.
