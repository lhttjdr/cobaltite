---
id: T0976
title: Lint: wrong findings of SQL005, DAT003 and the other rows of the audit
short: lint 误报与漏报
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0996-on-293
branch: t0996-on-293
depends: [T0903, T0975]
claims: [crates/cobaltite-lint, design/cases/format-lint.tsv]
progress: 100
batch: 294
---

## Brief

The other defect rows and the 18 no-test rows of design/cases/format-lint.tsv (T0903). First SQL005, which reports EXEC SQL ... PERFORM CHECK-SQL and PERFORM UNTIL SQLCODE NOT = 0, and DAT003, which reports the STATUS item of START of a thread. FML-040 (FLW004) and FML-067 (FIL001): no page settles them; write down which reading is more useful to the reader of a lint report, with reasons, for the PM.

## Cases

The rows are in design/cases/format-lint.tsv of the branch (FML-009 to FML-088); in short:

| Case | Expected | Source |
| --- | --- | --- |
| SQL005: test in a performed paragraph, after the PERFORM, by UNTIL (in line, out of line), IF with SQL in it; recursion | tested; a loop or paragraph without a test is reported | Pro*COBOL 10.2, 8-15 |
| SQL005: WHENEVER in the program before, in the containing one, CONTINUE there | holds on in the source file | 8-15 |
| SQL005: VAR, AT db DECLARE CURSOR, a declaration between statement and test | not reported, passed over | 8-15 |
| FIL001: part of the status group, PERFORM of the READ, UNTIL | tested | ISO/IEC FCD 1989:2001, 9.1.13 |
| FLW006: "a b" and "ab", N-1 and N - 1; more spaces, other case | two values; one value | lint.md |
| CIC002, CIC004: XCTL, RETURN with and without options, with RESP or NOHANDLE | reported, reported, not, not | SC34-7402-00, pp. 547-549, 882 |
| MET001: allow of a rule which is off, on, and turns off nothing | not stale, stale | lint.md |
| DAT003: START of a thread, RM registers; DAT001: ORACA flags with and without SQL | see the rows | fku0q6E4gsbdnxs7LoAIHg; RM pp. 14-21; 8-18, 8-19 |
| CAL002: CALL of a program with CICS without USING, and of one without CICS | not reported, reported | SC34-7401-00, pp. 34, 89 |
| formatter: *, / and D in column 1 of free format, `1 ,2`, the rows without a test | same program, run before and after | XXEVosWDQ2d60fSqs5d3mw; formatter.md |

### For the PM: two readings which no page settles

- **FML-040 (FLW004, PERFORM P1 THRU P2 and P1 falls into P2): better not reported** when the only fall-through is inside the range of the PERFORM itself. The THRU asks for exactly this, and `PERFORM X THRU X-EXIT` is the usual form in Micro Focus and Pro*COBOL code, so each such pair gives a finding which nobody can act on and hides the real ones. Reported stays: a fall-through out of the range, or into a paragraph which is also reached from the main line. Today: reported, as the table says.
- **FML-067 (FIL001, status moved to another item and that tested): better counted as a test.** `MOVE WS-FS TO WS-SAVE` and a common paragraph which tests its argument is a usual way to handle errors; the finding "no test of FILE STATUS" is wrong for its reader. Smallest rule: a MOVE of the status to an item which some condition of the program tests is a test. It can miss a case where the copy is tested elsewhere for another file, which is the smaller harm for a warning. The same would go for SQLCODE (SQL005). Today: reported, as the table says.

## Log

- 2026-12-29 06:01 Code, tests, docs (en, zh, ja), table and page are written, not built, tested or committed (no machine). 16 defect rows are corrected, among them FML-025 to FML-027 of the formatter, and 18 rows without a test have one.
- Outside of the claims: small changes in crates/cobaltite-semantics (uses.rs: START of a thread, RM registers, ORACA flags; calls.rs: header of a CICS program; `sets_sqlcode` made public), as DAT001, DAT003 and CAL002 are made there; and apps/cobaltite-cli/src/format.rs with its tests for the rows of the formatter.
- Not done: FML-036, FML-037 (flow.rs, claimed by T0959), FML-053, FML-054 (types.rs, claimed by T0916); the rows stay `defect`.
- 2026-12-29 06:15 FML-040 and FML-067 are done as the PM decided: FLW004 leaves out a fall-through inside PERFORM ... THRU, FIL001 counts a MOVE of the status to an item which a condition tests. ASSIGN TO DYNAMIC without a dialect is corrected in resolve.rs (row FML-089).
- 2026-12-29 06:15 The tests found one more wrong finding, corrected: SQL003 reported UPDATE and DELETE with WHERE in a PL/SQL block (FML-071). `--case` without a dialect changed a PICTURE with the currency sign (FML-024), corrected too.
- 2026-12-29 06:15 Commit 4175764ae. lint, semantics, graph, the CLI tests of format, lint, graph, calls, check_for: 46 binaries, 0 failed. Precheck of 4175764ae against 3f53c385f: ok, all six steps.
- 2026-12-29 06:38 The programs of tests/compile before and after `format`: all in five styles once (2130 runs, 508 s), the same but for `debugging`, which shows its line numbers. The test now takes each program in one style in turn, all with COBALTITE_GOLDEN=full (format 53 passed, 318 s with the full cobol85 tests). Interp: 59 binaries passed, before the last change, which is of that test and its row only. Pool folders deleted.
- 2026-12-29 06:39 SQL005 follows FML-067 (decision of the PM): row FML-090, code, test, docs (en, zh, ja) and page are written as an uncommitted change on 4175764ae, not compiled and not tested; it becomes a commit of its own. Copy: scratchpad t0976/sqlcode-copy.patch.
- 2026-12-29 06:49 review points 1 to 10 written, uncommitted, not built or tested: waits for a machine. Copy: /tmp/claude-1000/s/124976812947/scratchpad/t0976/review1.patch
- 2026-12-29 12:48 PM: closed, in main with 832f1be6c, 50e726f71. Left: FML-037 and 053 (false findings of FLW001 and DAT008), 036, 054 (now in found.md).

## Time

- 2026-12-29 05:49 → 06:01 runtime-engineer (written, not built)
- 2026-12-29 06:02 → 06:38 runtime-engineer
- 2026-12-29 06:43 → 06:49 runtime-engineer (review points written, not built)

## Result

Commit 4175764ae in t0903-audit-format-lint, on main 3f53c385f.

## Notes for others

- A line with only x"00" in column 1 makes the reader panic (`crates/cobaltite-core/src/data.rs:393`, `!ranges.is_empty()`), in `run` and `format`; binary of batch 292, dialect MF. Not touched here.

- T0959 (flow.rs): FLW001 says nothing of GO TO, STOP RUN, GOBACK or EXIT which no path reaches (FML-036: the page lint.md must say so, or they are reported), and reports a section which only an expression calls as a function (FML-037, GUID-5F718DAC).
- T0916 (types.rs): DAT008 reports NAME OF, CONVERTING and SUPPRESS of JSON GENERATE with an item of a table (FML-053), and COUNT OF, COUNT-MAX OF, COUNT-MIN OF of RM (FML-054).

## Review 1 (T0903, T0975, T0976; 2026-12-29 06:43): RETURN

2026-12-28T21:43:04.714Z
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

PM decisions: all of 1 to 10 are done now. 3: a condition-name of SQLCODE counts as a test. 5: a fall from one paragraph into the next is not reported when a PERFORM covers both (THRU or the section alone). 9: a limit in the design page.

## Review 2 (RETURN)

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
- 2026-12-29 06:49 pm: blocked: review 1 written in full, waits for a machine.

## State on 2026-12-29 09:30

T0903, T0975, T0976 and T0996 are one commit, 832f1be6c on 6392beb6e, in ../koopa-rs-t0996-on-293. precheck ok.

## Review 3 (RETURN)

Two separate verdicts. Both by reading: no cargo. "On main" = I ran main's existing `target/debug/cobaltite`; what the branch does comes from its code. My inputs: /tmp/claude-1000/s/124976812947/scratchpad/T0903-review2/*.cbl

A. 832f1be6c (T0903, T0975, T0976, T0996)

**T0903 PASS** (table and page), once the rows below are right. **T0975 RETURN** (point 2, small). **T0976 RETURN** (point 1). **T0996 RETURN** (point 3, words only).

I found no way in which the formatter silently changes a program or loses a character.

1. **T0976, a right SQL005 finding is lost (new in this commit).** `crates/cobaltite-lint/src/rules/mod.rs:508` `tested_after`, with `tests_sqlcode` in `rules/sql.rs`.
   - after2.cbl: `EXEC SQL DELETE ... END-EXEC. PERFORM WITH TEST AFTER UNTIL SQLCODE NOT = 0  EXEC SQL COMMIT END-EXEC  END-PERFORM.` The COMMIT overwrites SQLCODE before the first test.
   - Main reports the DELETE (line 9). On the branch the PERFORM step itself counts as the test, so it is silent. lint.md says "before the next SQL statement".
   - With TEST AFTER only the `Round` step tests. The out-of-line form (after.cbl) is silent on main too, and FIL001 has the same fault by reading (missed before). No row or test has TEST AFTER.
2. **T0975, valid free sources are still refused as "a defect of the formatter".** `clear_of_column_1` is not used for the lines of an EXEC block (`apps/cobaltite-cli/src/format.rs`, `cols_of`: `orig + delta`), and it does not know `$`.
   - hint.cbl: `EXEC SQL SELECT` at column 5 and `/*+ full(t) */ n ...` at column 5 below it. star.cbl: `* 2`. dollar.cbl: `PIC`, a comment line, `$$9.`
   - All three are refused on main; the branch leaves these paths as they were. Nothing is written, so nothing is lost.
   - design/format-lint.md §5 says "no other line may begin there", and FML-025 is `ok`. Correct the code, or add `defect` rows and limit the sentence. Missed before.
3. **T0996, old point 3 is only half answered.** `analyze` still does not tell the x"00" warning in this commit; T0999, which adds it, is `blocked`.
   - design/source-characters.md §5 says it is told "by every command", and the comment of `a_line_with_only_null_guid_4b78f3d5` says the graph has "the warning". The test asserts only `errors == []`.
   - Put it under Known limits and correct the comment, or merge T0999 with it.
4. **T0976, should: another item counts as a test.** `tests_sqlcode` uses `contains("SQLCODE")`, so `IF WS-SQLCODE NOT = 0` silences SQL005 although SQLCODE was never moved there (other.cbl: silent on main, code unchanged). A literal 'SQLCODE' in a condition does the same. FML-092 says a test of another item is reported. Compare whole names. Missed before.
5. **T0976, minor:** FLW004 says "falls through to the next one" for the last paragraph of a program, which has no next one (last.cbl, on main; same by reading). Missed before.
6. **Counts are missing.** For 832f1be6c the task files say only "precheck ok". T0996 still says "not built, not tested", and the counts of T0975 and T0976 are for older commits. Needed: commands and counts, with golden full, as cobaltite-core changed.

Earlier points: T0903/T0975/T0976 1 to 10 are all answered, with code, rows and tests. T0996 1, 2, 4, 5 and 6 are answered, 3 as above.
Also read, nothing found: `::` names, `--case` comparison, text behind x"1A", U+3000 and form feed, `put_around`, the uses and calls changes, en/zh/ja.

Proposed for cases.md: "A rule about a loop condition: TEST BEFORE and TEST AFTER, in line and out of line, with a statement in the body that overwrites what is tested"; "A guard for a column: every path that writes a line, EXEC blocks too."

B. 33458de46 (T1037)

**PASS on the code, on one condition: test results.** The task is still `running`, and its file says "not compiled, not run" after review 1. It needs the counts for this commit; the Windows part is only seen in the GitHub run.

- Review 1 is answered: compiled programs end with `ctx.exit(code)` (`crates/cobaltite-native/src/lib.rs:566`), and I found no other place there that cuts the number. `targets.rs` compares the bytes of names, with a test. status.md and written-files.md tell the old result in the three languages.
- `run` and `run --json`: the number is set only when the program returned, errors keep 3, and Linux is unchanged. `place` handles `..`, links and folders that are not there yet; the tests cover them.
- Doubt: CALLS-326 and CALLS-330 (GC) cite "measured (cobc 3.2)", but the Windows values 300 and -1 have no measurement named. Name one, or say that they follow from the system.

## Review of 832f1be6c answered: 2026-12-29 10:22

Commit 50e726f71 on 832f1be6c, in ../koopa-rs-t0996-on-293.

- T0976: WITH TEST AFTER only tests behind what the PERFORM executes (SQL005, FIL001; in line and of paragraphs): FML-102, 103. Whole names outside literals: FML-104. FLW004 says "end of the program" for the last paragraph: FML-106.
- T0975: lines of an EXEC block and lines which begin with `$` stay out of column 1 in free format: FML-105.
- T0996: design/source-characters.md section 5 and the comment of the test say what the test asserts. Not based on T0999: with it, `analyze` tells the warning, and the sentence can say so.
- Tests on the pool: `-p cobaltite-lint`, `-p cobaltite-cli --test format --test format_corpus --test format_encoding --test line_endings --test lint --test lint_cics --test lint_file --test lint_names --test lint_scope`, `-p cobaltite-rules --test design_cases --test docs_contents --test manual_pages`, `-p cobaltite-core -p cobaltite-cobol -p cobaltite-parser`: 58 result lines, 720 passed, 1 failed, which was a wrong expectation in the new test of FML-105. Corrected: `--test format` 57 of 57. `cargo check --workspace --tests`: no warnings. Golden full: not run, comes with the batch.
