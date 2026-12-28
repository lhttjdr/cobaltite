---
id: T0957
title: Micro Focus - READY TRACE. alone on a line is dropped without a word under TRACE
short: MF READY TRACE 单独一行被丢掉
state: blocked
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0957-mf-small
branch: t0957-mf-small
depends: [T0709]
claims: [crates/cobaltite-grammars/kg/Directives.kg]
progress: 93
batch: 294
---

## Brief

With the directive TRACE, `READY TRACE.` with its full stop alone on a line is taken as a directive line and dropped without a word. Case MFD-32 (`defect`). Find the pages of READY TRACE and RESET TRACE, correct the grammar, look at RESET TRACE and other statements a directive line can swallow. Golden full.

Found by T0709.

## Log

- 2026-12-29 06:33 runtime-engineer: code, tests, docs (en, zh, ja) and cases MFD-32, MFD-33 written, uncommitted, on 5ffa3efb9 (T0708/T0709). Run of the grammar crates, cli, java and golden full: golden passed, 6 tests failed by 4 causes (3 in the cases of T0958; `ENTER` after operands was taken for names, corrected in `verbPhrase`). Rerun on i-08c0835d41f384824, which ends at 06:52; the precheck may need another machine.

## Time

- 2026-12-29 04:54 start (merge of batch292 into 8ee1327a4 first), stopped 04:58
- 2026-12-29 05:40 → 06:52 runtime-engineer (T0957 and T0958 together)

## Result

Uncommitted in ../koopa-rs-t0957-mf-small on 5ffa3efb9, kept as refs/keep/t0957-t0958; T0958 is in the same tree.

- `READY TRACE.`, `RESET TRACE.` and `ENTER COBOL.` alone on a line are statements for MF, IBM and GC; the full stop ends an IF before them. With TRACE the first two are refused in run, compile, Java and check. ENTER is a comment for MF and IBM, refused for GC (cobc 3.2 has none). `ENTER` after the operands of a statement was taken for names: `verbPhrase` of Cobol.kg.
- Cases MFD-32, MFD-33. Guide: docs/using/directives.md, last section (en, zh, ja), its example tested.
- Runs on i-08c0835d41f384824: after the last change of the grammar, 111 binaries with 2510 passed (golden full, grammars, parser, semantics, interp, cli guide_directives, file_cases and check_for); later the Java test and design_cases passed. Before it, but not since: cobol, rules, lint, graph, format, the rest of cli `compile` and of java `micro_focus`.
- Not run: `compile` test `trace_and_enter_on_a_line_of_their_own_…` after its last edit (a comment case of the test was wrong; the cases before it passed), and the precheck. The machine ended at 06:50.

Affected: programs with such a line in an IF which is not ended (it ends there now), with TRACE (they stop now), with ENTER in GC (they stop now). Guide as above.

Next: with a machine, that test; two commits (T0958: files.rs, has_record_sequential, FILES rows, editions, reference/, README tables); precheck against 5ffa3efb9; --clean t0957-mf-small.

## Notes for others
- 2026-12-29 04:58 stopped before its first edit: the returned points of T0708 and T0709 come first (coordinator); the merge of batch292 is resolved in the worktree. Found: the full stop is lost too with NOTRACE, so an IF before the line goes on (cobc ends it); ENTER has the same defect; EJECT, SKIP and TITLE do not end the IF with cobc -std=ibm and mf either
