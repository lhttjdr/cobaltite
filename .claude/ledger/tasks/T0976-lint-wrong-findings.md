---
id: T0976
title: Lint: wrong findings of SQL005, DAT003 and the other rows of the audit
short: lint 误报与漏报
state: review
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0903-audit-format-lint
branch: t0903-audit-format-lint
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
- 2026-12-29 06:15 Commit 6192e48d8. lint, semantics, graph, the CLI tests of format, lint, graph, calls, check_for: 46 binaries, 0 failed. Precheck of 6192e48d8 against 3f53c385f: ok, all six steps.

## Time

- 2026-12-29 05:49 → 06:01 runtime-engineer (written, not built)
- 2026-12-29 06:02 → 06:15 runtime-engineer

## Result

Commit 6192e48d8 in t0903-audit-format-lint, on main 3f53c385f.

## Notes for others

- T0959 (flow.rs): FLW001 says nothing of GO TO, STOP RUN, GOBACK or EXIT which no path reaches (FML-036: the page lint.md must say so, or they are reported), and reports a section which only an expression calls as a function (FML-037, GUID-5F718DAC).
- T0916 (types.rs): DAT008 reports NAME OF, CONVERTING and SUPPRESS of JSON GENERATE with an item of a table (FML-053), and COUNT OF, COUNT-MAX OF, COUNT-MIN OF of RM (FML-054).
