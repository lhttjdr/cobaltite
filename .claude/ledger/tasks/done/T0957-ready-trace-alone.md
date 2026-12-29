---
id: T0957
title: Micro Focus - READY TRACE. alone on a line is dropped without a word under TRACE
short: MF READY TRACE 单独一行被丢掉
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0957-mf-small
branch: t0957-mf-small
depends: [T0709]
claims: [crates/cobaltite-grammars/kg/Directives.kg]
progress: 100
batch: 294
---

## Brief

With the directive TRACE, `READY TRACE.` with its full stop alone on a line is taken as a directive line and dropped without a word. Case MFD-32 (`defect`). Find the pages of READY TRACE and RESET TRACE, correct the grammar, look at RESET TRACE and other statements a directive line can swallow. Golden full.

Found by T0709.

## Log

- 2026-12-29 06:33 runtime-engineer: code, tests, docs (en, zh, ja) and cases MFD-32, MFD-33 written, uncommitted, on 5ffa3efb9 (T0708/T0709). Run of the grammar crates, cli, java and golden full: golden passed, 6 tests failed by 4 causes (3 in the cases of T0958; `ENTER` after operands was taken for names, corrected in `verbPhrase`). Rerun on i-08c0835d41f384824, which ends at 06:52; the precheck may need another machine.
- 2026-12-29 09:03 runtime-engineer: points 1 to 3 of review 1 corrected in the worktree, not compiled and not tested (no machine). Three patches for koopa-rs-join-files-294 in ~/.cobaltite/patches/batch294, in this order: t0708-t0709.patch (that tree lacks T0708 and T0709, on which T0957 rests), t0957.patch, t0958.patch. They apply to that tree as it was at 09:02; VERSION there stays 40.
- 2026-12-29 12:48 PM: closed, in main with ad05195e1. Left: none (tabs before EXEC: T1060).

## Time

- 2026-12-29 04:54 start (merge of batch292 into 8ee1327a4 first), stopped 04:58
- 2026-12-29 05:40 → 06:52 runtime-engineer (T0957 and T0958 together)
- 2026-12-29 08:52 → 09:04 runtime-engineer (review 1 of both, patches)

## Result

Uncommitted in ../koopa-rs-t0957-mf-small on 5ffa3efb9, kept as refs/keep/t0957-t0958; T0958 is in the same tree.

- `READY TRACE.`, `RESET TRACE.` and `ENTER COBOL.` alone on a line are statements for MF, IBM and GC; the full stop ends an IF before them. With TRACE the first two are refused in run, compile, Java and check. ENTER is a comment for MF and IBM, which is new support (main refuses it); GC refuses it as before (cobc 3.2 has none). `ENTER` after the operands of a statement was taken for names: `verbPhrase` of Cobol.kg.
- The procedure division is found by columns, also behind a tab, with its header on two lines, behind a full stop, and in a copybook (`procedure_after`; test `trace_behind_other_headers_hrlhlhdebu08_hrlhlhdebu09_hrcdrhcdir71` in cli `compile`, and the Java test extended).
- Cases MFD-32 to MFD-38 (IBM 34, GC 35 and 36). Guide: docs/using/directives.md, last section (en, zh, ja), its example tested.
- Runs on i-08c0835d41f384824: after the last change of the grammar, 111 binaries with 2510 passed (golden full, grammars, parser, semantics, interp, cli guide_directives, file_cases and check_for); later the Java test and design_cases passed. Before it, but not since: cobol, rules, lint, graph, format, the rest of cli `compile` and of java `micro_focus`.
- Not run: `compile` test `trace_and_enter_on_a_line_of_their_own_…` after its last edit (a comment case of the test was wrong; the cases before it passed), and the precheck. The machine ended at 06:50.

Affected: programs with such a line in an IF which is not ended (it ends there now), with TRACE (they stop now). Guide as above.

Open: `exec_after` counts columns by characters too, so Pro*COBOL blocks behind a tab in IBM and GC are to be looked at.

Next: with a machine, the tests above and the options dump; two commits (T0958: files.rs, has_record_sequential, FILES rows, editions, reference/, README tables); precheck against 5ffa3efb9; --clean t0957-mf-small.

## Notes for others
- 2026-12-29 04:58 stopped before its first edit: the returned points of T0708 and T0709 come first (coordinator); the merge of batch292 is resolved in the worktree. Found: the full stop is lost too with NOTRACE, so an IF before the line goes on (cobc ends it); ENTER has the same defect; EJECT, SKIP and TITLE do not end the IF with cobc -std=ibm and mf either

## Review 1 (RETURN)

By reading only: nothing compiled, no tests run. I tried small programs with the older main binary (built 29 Dec 00:53).

**T0957: RETURN**, points 1 and 2
1. **The guide is wrong about `ENTER`.** docs/using/directives.md (en, zh, ja) says older versions dropped the line with its full stop, for `ENTER COBOL.` too. Main refuses it in MF, IBM and GC: after `DISPLAY "ONE"` "COBOL is not defined", after `END-IF` or `CONTINUE` "not supported: ENTER COBOL". So ENTER in MF and IBM is new support, and in GC nothing stops that ran in these forms. Correct the guide, and "with ENTER in GC (they stop now)" in the Result.
2. **Tabs in IBM and GC.** `procedure_after` (compiler_directives.rs) takes columns 8 to 72 by counting characters. MF pads tabs before that; IBM and GC keep them. From `<tab>PROCEDURE DIVISION.` it reads "DURE DIVISION.", so `READY TRACE.` is still dropped with its full stop and the IF goes on, against the guide. Main runs such tabbed sources. Count columns by position; add a test for IBM and GC.
3. Minor: a header split over two lines (`PROCEDURE` / `DIVISION.`) is missed too, in MF as well, so with TRACE the line is dropped without a word. Add rows for this, for a copybook holding `READY TRACE.` (by reading it works), and for IBM and GC: MFD-32 and 33 cite only MF.
4. Otherwise good: HRLHLHDEBU08, HRCDRHCDIR71, HRLHLHPDF901 and IBM 6.4 pp. 698 and 699 support the results. The TRACE refusal is tested in run, compile, Java and check. No data flow change needed. Still to run: the `compile` test after its last edit, and precheck.

**T0958: PASS**, with these in the same commit
1. `RECORD BINARY SEQUENTIAL` of GnuCOBOL is accepted (ir/src/files.rs) without a row or test.
2. The cobc 3.2 measurements (RECORD and BINARY SEQUENTIAL; READY TRACE and ENTER of T0957) and "from 1.2" of the Compatibility Guide are not in docs/evidence. Record them.
3. The compatibility README does not say that `BINARY SEQUENTIAL` of Micro Focus is not executed yet (FILES-343); only design/files.md does. fhform, fhdfed and BKFHFHORGSS004 support the rest.

**Conflicts with koopa-rs-join-files-294** (trial merge of its present files, nothing written there)
- Text: java/src/files.rs, runtime/src/connection.rs, rules/tests/files.rs, rules/tests/probe.rs, option-effects.md (zh, ja), reference/SHA256SUMS.
- By hand, although they may merge cleanly: `VERSION` of cobaltite-native (36 here, 40 there: take a new number), the count 70/71 in rules/tests/files.rs, options_dump/hashes.tsv, and line numbers in unspecified-inventory.tsv.
