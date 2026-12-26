---
id: T0756
title: Micro Focus - PIC N parameters in the check of a CALL against its prototype (refused as UCA034, PIC G is taken)
state: blocked
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 5
progress: 85
updated: 2026-12-26 20:41
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0736]
---

## Brief

Valid code refused: PIC N is DBCS by default (HRCDRHCDIR8A) and should be checked as PIC G is; national items (NCHAR"NATIONAL", NSYMBOL) by their own page, if one settles them. With run, compiled and Java tests, and the national test missing in T0736.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 5 min of it here)

## Log

- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 20:04 pm: created from the report of T0736.

## Result

PIC N (DISPLAY-1 by NSYMBOL"DBCS", the default) is of class alphanumeric in the check, as PIC G; `N"..."` and `G"..."` count 2 bytes for each character; NX and GX with NSYMBOL"DBCS" are not supported. With NSYMBOL"NATIONAL" national items fit only the same description: else UCA034, UCA030 for an alphanumeric parameter.

Tests: `pic_n_and_dbcs_literals_and_call_prototype_...` (interp), `national_items_and_literals_...` (semantics; the interpreter refuses national items of MF itself), `pic_n_and_call_prototypes_...` (Java), `call-prototypes-dbcs-mf` (compiled).

Patch and EC2 commands: T0681, Result.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:50 reviewer, T0681.patch on 2189b8564 (by reading, nothing compiled): **PASS**. Nothing wrong found. PIC N, N"..." and G"..." count as DBCS (HRCDRHCDIR8A); the refusals (too short, NX, UCA034 and UCA030 with NSYMBOL"NATIONAL") are tested where they occur.
- 2026-12-26 20:51 pm: review PASS; waits for the EC2 round.
