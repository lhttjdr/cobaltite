---
id: T0976
title: Lint: wrong findings of SQL005, DAT003 and the other rows of the audit
short: lint 误报与漏报
state: review
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0996-on-293
branch: t0996-on-293
depends: [T0903, T0975]
claims: [crates/cobaltite-lint, design/cases/format-lint.tsv]
progress: 95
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
