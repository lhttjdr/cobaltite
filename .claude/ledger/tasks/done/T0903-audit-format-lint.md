---
id: T0903
title: Audit of finished work - Formatter keeps the meaning; lint and check without false hits
short: 补查：格式化和 lint
state: merged
priority: high
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0996-on-293
branch: t0996-on-293
depends: []
claims: [design/cases/format-lint.tsv]
size: M
estimate_h: 2
actual_min: 58
progress: 100
updated: 2026-12-29 12:48
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: the formatter on the whole corpus: the program after it gives the same tree and the same result; lint and check on programs which are right: every hit looked at. The AI loop rests on these.

## Time

- 2026-12-29 04:43 → 05:41 runtime-engineer (58 min)

## Cases

`design/cases/format-lint.tsv` (83 rows: 40 ok, 18 no-test, 25 defect), page `design/format-lint.md`.

## Defects

Not corrected. Seen with the binary of batch 292, the formatter too. "Silent" = written with exit 0.

High
1. **FML-023, silent change of meaning.** `format --case upper|lower` changes member names after `::` which are reserved words: `S::Close()` -> `S::CLOSE()`, `S::Length` -> `S::length`, `type System.IO.File::Delete("x")` -> `::delete`, `S::Replace` -> `::replace`. `IndexOf` stays. Expected: names stay (docs/using/formatter.md); Java finds methods by case (6xX_eDqbHyb7NUoFcytpIg, VC 11.0 en). Not seen by the comparison, because it folds case (`shape` in `apps/cobaltite-cli/src/format.rs`). Likely also: every name in a place where a reserved word is allowed as a name; the comparison should fold only what was changed on purpose.
2. **FML-020, FML-021, silent change inside EXEC.** The block begins on a line after another sentence, and the sentence has a comment line inside: `DISPLAY "A". EXEC HTML <P  CLASS="a   b">  x   y </P>` loses the double spaces outside the quotes, so the page sent changes; `SELECT  'x   y'  ||  "Q  r"` and `FROM ( A )  LENGTH( 5 )` are respaced; with `--width 40` a line of the block is broken. Expected: "Nothing inside the block changes". Place: `reflow`, which has no guard for EXEC tokens. Likely also: EXEC CICS, EXEC ADO.
3. **FML-029, silent change of meaning.** The escape character x"00" of NULL-ESCAPE, the default of MF, is dropped from the file: `DISPLAY "A<00><1A>B"` ran and showed 41 1A 42; formatted it is `"A<1A>B"` and `run` refuses it (with EOF-1A the source would end there). `"A<00>B"` and `"A<00><tab>B"` are refused by `run` before, and after formatting they run and show "AB" and "A     B". Expected: both characters stay (GUID-4B78F3D5, GUID-F58A04C3, VC 11.0 ja). The reader removes the null (`crates/cobaltite-cobol/src/sources/source_characters.rs`), so neither the layout nor the comparison sees it. With EOF-1A given, compile/eof-1a-mf.cbl is refused as a "defect of the formatter". Seen too: with NODBSPACE a double-byte space in a literal is written to the file as two spaces; the output stays the same as long as the directive is given.
4. **FML-030, silent loss of text.** With EOF-1A, x"1A" and all behind it on its line and after it are deleted from the file; the program stays the same, the user's text is gone. Expected: kept or refused.
5. **FML-073, FML-074: SQL005 reports the commonest right programs.** `EXEC SQL ... END-EXEC. PERFORM CHECK-SQL.` and `PERFORM UNTIL SQLCODE NOT = 0` around the FETCH: "SQLCODE or SQLSTATE is not tested". Expected: no hit, control reaches the test (Pro*COBOL Programmer's Guide 10.2, 8-15). FIL001 already follows PERFORM.
6. **FML-048: DAT003 "never given a value"** for the item of `START "THREAD-2" ... STATUS IS IDEN-4` (Oracle's orathrd2.cbl:69). Expected: the START sets it (fku0q6E4gsbdnxs7LoAIHg, VC 11.0 en). Likely also: the data flow JSON, which rests on the same uses.

Medium
7. FML-076: SQL005 on `EXEC SQL VAR x IS ...` (Oracle's sample2, 3, 4, 14) and `AT db DECLARE c CURSOR`: declarations, not "executable" (10.2, 8-15).
8. FML-075: SQL005 forgets a WHENEVER of an earlier program of the source; its scope is the source file (10.2, 8-15).
9. FML-043, FML-044: FLW006 takes `WHEN "a b"` / `WHEN "ab"`, and `WHEN N-1` / `WHEN N - 1`, as repeated: all spaces are removed, in literals too.
10. FML-056: CAL002 "has only 0 parameters, but gets 2 arguments" for a CALL with DFHEIBLK DFHCOMMAREA of a CICS program without USING; the translator adds them (SC34-7401-00, pp. 34, 89). Seen in cics-return-ibm, cics-called-ibm, cics-link-* of tests/compile.
11. FML-053: DAT008 "needs 1 subscript" for NAME OF and NAME ... OMITTED of JSON GENERATE / PARSE, where none is allowed (Enterprise COBOL 6.4 LR pp. 376, 388; markup-json-ibm.cbl:48, 92, 94). Likely also: XML GENERATE, TYPE and SUPPRESS phrases.
12. FML-046: DAT001 "never used" for ORASTXTF, ORACCHF, ORADBGF, ORAHCHF (10.2, 8-18, 8-19; sample6 to sample8).
13. FML-068: FIL001 does not count a test of a part of a group status (`IF GS1 NOT = "0"`).
14. FML-037: FLW001 "never executed" for a section used only as a function (compile/sections-mf.cbl:34; GUID-5F718DAC, VC 9.0 ja).
15. FML-025, FML-026: valid free sources refused as "defect of the formatter": a line which begins with `*`, `/` or `D ` lands in column 1. Nothing is written.
16. FML-027: `DISPLAY 1 ,2` and `FUNCTION MAX(1 ,2)` refused the same way: the space before the comma goes. The point has a guard, the comma none.
17. FML-080: CIC002 misses XCTL and RETURN (also POP HANDLE, p. 418), which have conditions (SC34-7402-00, pp. 882, 547).

Low
18. FML-049, FML-054: DAT003 and DAT008 on the registers MAX-VALUE OF, COUNT OF ... of RM/COBOL (registers-rm.cbl; LRM pp. 14-21).
19. FML-036: FLW001 is silent about a GO TO, STOP RUN, GOBACK or EXIT which no path reaches; the docs name only paragraphs with EXIT.
20. FML-082: MET001 for `allow` of a rule which is off: the docs' own example with FLW003 gives a warning and exit 1.

To decide, not graded: FML-040 (FLW004 inside its own THRU range) and FML-067 (FIL001 with a copied status) are pinned by tests; no page settles them. `--case lower` leaves INTRINSIC of REPOSITORY in capitals.

## Log

- Before and after `format`, run of each program in five styles, binary of batch 292: 416 programs of tests/compile (2080 results: 2065 same, `described` differs between two runs of itself, `sql-ibm` only in the name of the folder, `eof-1a-mf` is FML-029); 679 programs in the texts of Rust tests; the first 522 of 1321 programs of the GnuCOBOL test suite (900 s limit; differences only in the words and spaces of a source quoted in a message); 16 samples of Oracle formatted. In the differences only the place of the first one was looked at. NIST was not run before and after; `cobol85` of format.rs holds that it formats.
- lint and check on the 411 programs and the samples of Oracle: each hit of the rules looked at; the defects above are what was wrong.
- The probes and scripts are not in the repository; each defect has its text above.
- 2026-12-29 12:48 PM: closed, in main with 832f1be6c, 50e726f71. Left: FML-036, 037, 053, 054 are the rest of T0976.

## Result

Table of 83 rows and page of the area. 25 rows are defects (20 points above). First: three ways in which `format` silently changes what a program means (member names with --case, EXEC blocks, the escape character x"00") and one in which it loses text (behind x"1A" with EOF-1A). SQL005 reports the commonest right programs.
Commit 543f23736 in t0903-audit-format-lint. No code changed.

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
