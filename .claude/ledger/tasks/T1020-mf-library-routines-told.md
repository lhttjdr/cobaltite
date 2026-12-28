---
id: T1020
title: Micro Focus library routines we do not have: refused before the run, told by check and lint
short: MF 库例程缺失时未提示
state: review
priority: high
size: M
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1020-library-told
branch: t1020-library-told
depends: []
claims: [crates/cobaltite-rules, crates/cobaltite-ir, crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-java, crates/cobaltite-graph, crates/cobaltite-interp, crates/cobaltite-lint, apps/cobaltite-cli]
progress: 20
actual_min: 8
started: 2026-12-29 07:36
updated: 2026-12-29 07:44
batch: 294
---

## Brief

None of the 229 CBL_/PC_ routines is executed (list in tasks/T1009-*.md). CALL "CBL_..." with ON EXCEPTION takes that branch in silence and the run ends with 0; without it the run stops after earlier output with there is no program; check, check --for and lint say nothing; X"E5", X"91" and X"F4" stop with a misleading UTF-8 message. Wanted: a CALL of a literal which the vendor pages list as a routine of its library, and which no program or stub of the user provides, is refused before anything runs, naming the routine and its page, in run, compiled and Java; check and lint report it; the graph names it as a library routine. A name in an item: refused at the CALL. IBM, GnuCOBOL and ACU libraries: the same if their pages list them, else a note. Case table first.

## Log

- 2026-12-29 07:36 runtime-engineer: started; worktree from batch293 (6297cc619); case table first, no code.
- 2026-12-29 07:44 runtime-engineer: tried with target/debug/cobaltite of 00:53 and cobc 3.2; case table (84 rows: 54 defect, 29 no-test, 1 unsettled) in design/cases/library-routines.tsv, page design/library-routines.md, searches and cobc measurements in docs/evidence/README.md of the worktree, uncommitted. Only a script of mine checked them, not cargo test design_cases. calls.tsv is T0869's, so the table is a file of its own. Progress 20 %: step 1 of the brief. Blocked: the table waits for its review.
- 2026-12-29 07:44 runtime-engineer: size S is too small, it is M: list of names, three ways, check, lint, graph, guide in three languages. About 4 h are left, by T0877 and T0879 (249 and 198 min), which also changed all ways.

## Time

- 2026-12-29 07:36 → 2026-12-29 07:44 runtime-engineer (8 min)

## Result

## Notes for others

- 2026-12-29 07:44 runtime-engineer, to decide with the review of the table:
  1. Compiled programs (LIB-030): compile warns, the program refuses at its start, as [[calls]] of COBALTITE_INPUT is known only then. Refusing in compile would break answers which work today.
  2. GnuCOBOL (LIB-075): cobc takes its own routine also when a program of the user has the name; we run the user's today, a wrong result. The table refuses it, against "no program of the user" in the brief.
  3. The list is longer than the 229: MF_CLIENT_STATE_* (7), mFFH and MFFH_MODIFY_* (3), and the C$, M$ and I$ routines in the contents of VC 11.0 ja. Taken in.
  4. A CALL which is not reached stops the program too (LIB-004, LIB-005).
- Claims needed beside those above: cobaltite-rules (the list), cobaltite-ir, cobaltite-native, cobaltite-llvm, cobaltite-java, cobaltite-graph, cobaltite-cli. T0883 has calls.rs of cobaltite-java now.

### Decisions (PM, 2026-12-29)

1. LIB-030: compile warns, the compiled program refuses at its start. Yes.
2. LIB-075, GnuCOBOL: refused also when the user has a program of that name, as cobc runs its own (measured). Yes.
3. LIB-004, 005: a CALL that is never reached stops the run too: what cannot be executed is refused before anything runs (design rule); the message names the remedy.
4. LIB-008, 009: the names beyond the 229 are in the list. Yes.
5. The wider claims are given; crates/cobaltite-java/src/calls.rs only after T0883.
