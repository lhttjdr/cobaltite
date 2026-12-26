---
id: T0756
title: Micro Focus - PIC N parameters in the check of a CALL against its prototype (refused as UCA034, PIC G is taken)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 10
progress: 100
commits: [b517bde34, 53b2341ab]
updated: 2026-12-27 01:33
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0736]
---

## Brief

Valid code refused: PIC N is DBCS by default (HRCDRHCDIR8A) and should be checked as PIC G is; national items (NCHAR"NATIONAL", NSYMBOL) by their own page, if one settles them. With run, compiled and Java tests, and the national test missing in T0736.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 5 min of it here)
- 2026-12-27 00:46 → 01:33 runtime-engineer (EC2, one session for T0756, T0681, T0682, T0770; 5 min of it here)

## Log

- 2026-12-27 01:33 runtime-engineer: tested on EC2, committed b517bde34.
- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 20:04 pm: created from the report of T0736.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

PIC N (DISPLAY-1 by NSYMBOL"DBCS", the default) is of class alphanumeric in the check, as PIC G; `N"..."` and `G"..."` count 2 bytes for each character; NX and GX with NSYMBOL"DBCS" are not supported. With NSYMBOL"NATIONAL" national items fit only the same description: else UCA034, UCA030 for an alphanumeric parameter.

Tests: `pic_n_and_dbcs_literals_and_call_prototype_...` (interp), `national_items_and_literals_...` (semantics; the interpreter refuses national items of MF itself), `pic_n_and_call_prototypes_...` (Java), `call-prototypes-dbcs-mf` (compiled).

Patch and EC2 commands: T0681, Result.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:50 reviewer, T0681.patch on 2189b8564 (by reading, nothing compiled): **PASS**. Nothing wrong found. PIC N, N"..." and G"..." count as DBCS (HRCDRHCDIR8A); the refusals (too short, NX, UCA034 and UCA030 with NSYMBOL"NATIONAL") are tested where they occur.
- 2026-12-26 20:51 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### EC2, 2026-12-27 01:33

Committed with T0681 in b517bde34.

Tests on the final tree: check 0 warnings; rules, ir, native, parser, java, cli, interp sql and micro_focus_prototypes: 0 failed. Before the last docs and spec changes: grammars, semantics, all of interp, golden full with NIST: 0 failed (NIST Java and compiled skipped, for the merge batch).
- 2026-12-27 01:33 pm: committed, tests green; short review of the grammar point.
- 2026-12-27 01:34 pm: PASS.
