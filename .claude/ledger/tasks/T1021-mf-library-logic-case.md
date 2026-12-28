---
id: T1021
title: Micro Focus library: CBL_TOUPPER, CBL_TOLOWER and the logic routines
short: MF 库例程：大小写与位运算
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t1021-library-text-logic
branch: t1021-library-text-logic
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java]
progress: 20
batch: 294
---

## Brief

CBL_TOUPPER, CBL_TOLOWER, CBL_AND, CBL_OR, CBL_XOR, CBL_NOT, CBL_EQ, CBL_IMP, CBL_NIMP, CBL_NOR, and what else of this group the list in tasks/T1009-*.md has with a full page. Research, case table, then run, compiled and Java; data flow knows which parameters are written; compatibility tables.

## Log

- 2026-12-29 08:17 runtime-engineer: started; worktree has T1020 staged. Rows taken from the researcher's table of 08:15 (57 rows, all points of the review answered).

## Time

- 2026-12-29 08:17 → (open) runtime-engineer

## Result

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-text-logic.tsv` (34, 8 unsettled), page `design/mf-library-text-logic.md`, evidence `#mf-library-text-logic`; commit 19e36d712 in `t0997-mf-research`. X"F4" and X"F5" are included. CBL_NOR and CBL_NIMP are no Micro Focus routines: take them out of the brief. Logic routines leave RETURN-CODE as it is.

### Decisions (PM, 2026-12-29)

CBL_NOR and CBL_NIMP are out: in no Micro Focus manual. The table is reviewed before the code.

## Review 1 (RETURN)

Reviewed with T1022: the text and the decisions are in tasks/T1022-*.md.

- 2026-12-29 (manual-researcher), after review 1: table redone by the pages of ED 7.0 and VC 12.0, 57 rows, 10 unsettled; commit c9150b6f8. The rules for the CALL of every routine are in `design/mf-library-text-logic.md`, "The CALL of a routine". The lower-case example is HRCLRHCALL79, not 3J; the default call convention disregards the case (HHMXCHMIXL19).
