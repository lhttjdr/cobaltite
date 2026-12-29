---
id: T1163
title: A COPY inside a data description whose copybook is missing is ignored and the program runs
short: 描述中的 COPY 缺文件仍执行
state: merged
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: ../koopa-rs-t1163-copy-left
branch: t1163-copy-left
depends: []
claims: [design/copy-replace.md, design/cases/copy-left.tsv, crates/cobaltite-semantics/src/build.rs, crates/cobaltite-semantics/src/layout.rs, crates/cobaltite-semantics/src/syntax.rs, crates/cobaltite-ir/src/syntax.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-ir/src/prototypes.rs, crates/cobaltite-parser/src/parser.rs, crates/cobaltite-parser/src/tokens.rs, crates/cobaltite-parser/src/preprocessing/, crates/cobaltite-backend/src/parser.rs, docs/using/copybooks.md]
progress: 100
batch: 297
actual_min: 47
commits: [b978c23eb, 6af9db355, 07ffd2515, a05e0c86f, 2a5dd1862, 6f93a2d60]
updated: 2026-12-30 05:28
---

## Brief

`01 X PIC X(4) COPY NOTHERE.` with a missing copybook: run, compile and java execute the program with rc 0, without a word (MF and IBM); `COPY NOTHERE.` alone and `01 X. COPY NOTHERE.` are refused (something is missing here). Refuse everywhere where a COPY stays in the text: run, compile, java and test, with and without preprocessing (T0964 rows OLC-039, 095, 096 expect this message). Also: check without --preprocess tells nothing of a program with COPY statements; say it once (design rule: nothing is lost without a word).

## Log

- 2026-12-30 00:59 internal-designer: design b978c23eb in t1163-copy-left: section "A COPY or REPLACE left in the text" of design/copy-replace.md, table design/cases/copy-left.tsv (CPL-001 to 026; range 001 to 049 taken). About 100 small programs tried with run of the existing binary. Silent today: COPY behind a clause of a data description entry (every data section, nested and called programs, level 77), REPLACE outside sentences without --preprocess, ++INCLUDE in a comment line with PANVALET"2" without --preprocess, OSVS comment-entry. All other places refuse already. java tried for two programs, compile writes the program, but no compiled program starts on this machine (a valid one neither).
- 2026-12-30 01:03 internal-designer: 6af9db355, the four points of t1163-design-review1.md corrected; CPL-027 to 030 new (order of certainty, undefined names, PROCEDURE DIVISION in the copybook).

- 2026-12-30 01:04 internal-designer: 07ffd2515, which findings of check depend on the place of the COPY; CPL-031, 032.

- 2026-12-30 01:05 grammar-engineer: code started from the passed design (07ffd2515).
- 2026-12-30 01:21 grammar-engineer: code, docs and tests written; rows (copy_left.rs, 93 programs) and guide tests ran in the pool, last two test corrections open. Two places of the design did not hold and are changed in design/copy-replace.md, to be read again: (1) `incomplete` alone cannot take the length away (`05 A PIC X.` before `COPY M.` has it too), so the item has `lacks_clauses`; (2) CPL-025 said that no data flow is claimed, but the graph has never held it back for a missing copybook, and step 3 says the code of the graph is not changed. Related tests are running.
- 2026-12-30 01:42 grammar-engineer: a05e0c86f committed; precheck all steps ok, golden full 459/459 and 510/510, 0 differ.
- 2026-12-30 02:19 grammar-engineer: code review 1 corrected in 2a5dd1862: left_in_text takes sentences too; a REPLACE left before a unit in the programs around it is a gap of the unit (it ends with the separately compiled program); IGNOREEXEC and level 88 in the warning; units.md. Rows CPL-033 to 036. Precheck all steps ok, no further changed results.
- 2026-12-30 03:02 grammar-engineer: 6f93a2d60: no COPY of an EXEC block in the warning (CPL-037), CPL-026 `read`.

## Time
- 2026-12-30 01:46 → 2026-12-30 02:19 grammar-engineer (correction of review 1, in turns with T0964)

- 2026-12-30 00:49 → 00:59 internal-designer (10 min)
- 2026-12-30 01:05 → 2026-12-30 01:42 grammar-engineer (37 min)

## Result

Code, tests and guide in a05e0c86f (t1163-copy-left); precheck: commit, text, check, clippy, rules, results, tests ok.

- Rows: CPL-001 to 025 and 027 to 032 have a test in apps/cobaltite-cli/tests/copy_left.rs (95 programs in run, compiled, Java, check, lint and graph, and 7 tests for check, lint, layout, `--for`, graph, `test`). CPL-026 stays a defect.
- Guide: docs/using/copybooks.md (en, zh, ja), section "A COPY which is not done stops the program", run by guide_copybooks.rs; json.md, lint.md.
- Tests: core, parser, semantics, backend, graph, lint, interp whole; java programs, micro_focus, gnucobol, keyed_and_sorted; 25 test files of cli; lsp; golden full; three_ways for the 92 changed programs, 0 differ. First run 3720 passed, 4 red: two of backend.rs compared all messages (now with the new one), one JVM option in the new test, one wrong selection of mine; all green in the second run.
- Results of run: 660 programs of the tests have another result: 655 were refused before and have only other words; 5 (++INCLUDE in a comment line with PANVALET"2", crates/cobaltite-parser/tests/dialects.rs, two tests) ran without the file and stop. None had to be corrected: these tests only parse them.

Design changed while coding, to be read again (design/copy-replace.md, step 2 and 3; CPL-025, CPL-007):
1. `incomplete` is also on `05 A PIC X.` before `COPY M.`, whose length is known; a second mark `lacks_clauses` takes the length away.
2. An item without a length gave more errors at the entry and at each use ("does not have storage of its own"): they are now the one error of the COPY.
3. CPL-025 expected no data flow in the graph. The graph has it for every missing copybook today, and the page says its code is not changed: the row now says that.
4. CPL-007 has a call prototype too.

## Notes for others

- `check` tells nothing of text which the grammar skips in an entry of level 88 (`88 T1 COPY NOTHERE.` without --preprocess); run refuses it. Under "Known limits" of the page.
- A COPY in an FD (`FD F COPY M.`) is added to `gaps` only at the end, as the design has it: a wrong level behind it stays a certain problem, though the copybook could bring the record.
- tools/dev/tests-for.py gives `COBALTITE_CASES=not-lowered` for a change of reads/not-lowered.tsv, which is no case; the program's name (dfl286) is.
- The parser of the desktop without preprocessing (GrammarParser) does not see `++INCLUDE` in a comment line; the design has it only in cobol_tokens_with_codes.

## Review 1 (RETURN)

T1163 design, b978c23eb: **RETURN** (points 1 to 3; 4 is small). By reading, plus trials with the existing binary in `/tmp/claude-1000/s/880630107846/scratchpad/t1163` and `t1163b`. compile was not run; analyze and the indexer by reading only.
1. **Plain `check` and lint change their exit status, against step 3 ("nothing is to be changed there") and step 5.** `certainty()` in `build.rs` depends on the order: a finding before the first gap is Sure, one after it Unsure. With `gaps` filled at the start of `program()`, all become Unsure. Trial: `05 X PIC X.` then `COPY NOTHERE.` is "problem: level 05 item without a level 01 item", rc 1, today; with the COPY first it is "uncertain", rc 0. The first would become the second, and a certain mistake is lost. Keep the order (all five callers of `certainty()`), and add a row for both orders.
2. **`01 X COPY NOTHERE.`: `check` and lint go from rc 1 to rc 0**, with and without `--preprocess`, as step 2 removes "the length of X is not known". That may be right, but the page says the status stays. Decide it, tell it under what changes and in the guide, and give CPL-008 and CPL-023 the exit status.
3. **Two expected messages will not come:**
   - CPL-016, second half: a COPY between END PROGRAM and the next program makes a unit without a heading. `lower.rs` (near line 471) returns there with `refused` only, before `Lowerer::check`, so `gaps` are never told. Today: only "what starts here is not a program" (`btw.cbl`). The same for REPLACE (`btr.cbl`). Tell `gaps` there too.
   - T0964's **OLC-096**: its R6 is a parse error, so lowering, the only place with this message, is not reached (`both.cbl` shows it with a bad `$IF`: "Could not parse", nothing on the COPY left). The program is refused, but the inner COPY has only "Recursive inclusion". Correct that row, or tell the left COPY in the parser too. OLC-039 and OLC-095 do get their message.
4. **Guess for the coder:** `GrammarParser` returns `preprocessing: Vec::new()` today. Say that the new `Problem` goes into that field as well as into `warnings`; the graph and the unit key read only the field.
**Holds:** every COPY I put inside a sentence is refused today (CALL USING, IF, EVALUATE, DISPLAY, MOVE, PERFORM, ON SIZE ERROR, dead code), and the search of the whole unit covers the other places of the grammar, nested units included. REPLACE before IDENTIFICATION DIVISION (today rc 0 and no output, `r0.cbl`) falls under it. Comments, literals, comment-entries and names are no such nodes. run, java, test and `check --for` all lower. The old words are in the two tests named. The indexer gets one line per file, as only one of the two parsers reads a file.

## Review 2 (RETURN)

T1163 code review, a05e0c86f: **RETURN** (1 and 2 share a root, which is also in the design; 3 and 4 are small). By reading. For 1 and 2 I also ran small programs with main's binary; the patch leaves those branches as they were. No binary of the commit was run.
1. **A COPY or REPLACE in a USE FOR DEBUGGING section, without WITH DEBUGGING MODE, still runs, with a wrong result.** `left_below` (semantics/src/syntax.rs:415) stops at `sentence`, trusting the lowering to refuse it, but ir/src/statements.rs:374 skips such a section as a comment. With `REPLACE ==OLD-X== BY ==NEW-X==.` in its paragraph and `DISPLAY OLD-X` in the main part, MF, IBM and GC show OLD without `--preprocess` and NEW with it. `COPY NOTHERE.` there gives RAN, rc 0, with and without `--preprocess`. This breaks the page ("wherever the statement stands") and the guide. CPL-015 has only USE AFTER ERROR; a row and test are missing. Compile and java use the same lowering.
2. **A REPLACE in a sentence leaves `check` certain, against the guide and the design table.** `REPLACE ==OLD-X== BY ==X==.` in a paragraph, then `DISPLAY OLD-X`, gives "problem: OLD-X is not defined", rc 1, on a valid program. The guide says "uncertain" for a program with "such a COPY or REPLACE", and the design says "anywhere in the program". CPL-029 tests only WORKING-STORAGE. COPY in a sentence gives the same rc 1.
   Way out for 1 and 2, back to the design: `left_in_text` also takes those in sentences. `fail` already drops an error with equal place and text. Then "outside the sentences" in the guide's table of affected programs (en, zh, ja) needs the debugging section too.
3. **False warning with IGNOREEXEC** (reading only): parser/src/parser.rs:874 counts before `drop_ignored_exec` (:883). An `EXEC SQL INCLUDE M END-EXEC` of the procedure division, a comment there, is told as "was not read … give --preprocess". Count after the drop, and add a test. `GrammarParser` never drops these, so it needs the same care.
4. **docs/ai/graph-export/units.md:129 is not updated.** With `expand = false` a unit now has one warning for all its statements, at the first one. The page tells only of a missing or refused copybook, with the place of its COPIES edge.
**No fault found in:** entries of every data section, nested and second programs, prototypes, units without a heading; other files given to the same run (refused before output); the `lacks_clauses` readers; order of certainty; `check --for`; one warning per file; `as_written` for the formatter; dfl286; json.md and lint.md in three languages. OLC-039 and 095 will get this message. The two tests named for the 5 stopped programs fit the PANVALET change; I did not count the 5.
**Doubt, for the design:** a REPLACE between two programs is a gap only of its own unit, so names in the next program stay "problem" though it covers them.
**Proposed line for cases.md:** "Text which the lowering skips as a comment (USE FOR DEBUGGING without the mode, IGNOREEXEC): does a COPY, REPLACE or directive in it still count for the rest?"
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
