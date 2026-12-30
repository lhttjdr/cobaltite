---
id: T1134
title: Micro Focus - CHAIN is refused
short: MF：CHAIN 语句
state: review
priority: high
size: M
estimate_h: 8
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1134
branch: t1134
depends: [T0886]
claims: []
progress: 20
actual_min: 11
started: 2026-12-31 08:03
updated: 2026-12-31 08:14
---

## Brief

Cut out of T0886: the statement CHAIN. Existing rows: CALLS-145..147 (design/cases/calls.tsv:146-148), STR-189 (program-structure.tsv:190), LIB-052 (library-routines.tsv:54); new rows CALLS 1793-1810 (row-ids.md:251). Open by page: EXTERNAL data after CHAIN, open SQL connection, CICS, cobaltite test — all refused as "not yet" (PM D2/D3).
PM decisions (2026-12-31): D1 HRLHLHPDF806 "moves the value" governs over HRLHLHPDF804 BY REFERENCE (state contradiction and choice in study/design/guide); D2/D3 no-page cases refused "not yet" (unregistered, told at point); D4 MF only (other dialects refused as today); D5 CALL PROGRAM/DG/NOCANCEL stay refused; D6 lint follows check's rules; D7 three-ways parity (Java implements what pages settle, else refuses "not yet" with three_ways exception + guide); D9 CHAIN from nested refused "not yet". T1134 = S1 only (core CHAIN + CHAINING, 3.5 h; with three ways); S2 USING/refusals 2.5 h, S3 names/analysis 1.5 h, S4 open points/docs 1.5 h are separate tasks later (total 9 h).

## Log
- 2026-12-31 08:03 task-investigator: loop 0 study started; binary 2026-12-30 12:41 probed on CHAIN programs in /tmp/t1134; pages HRLHLHPDF806/804/805/602, HRCDRHCDIR3F, HRLHLHDDGI01U914, HRCDRHCDIRCF, HRCLRHCALL4E, VC 12.0 en re-scan (71,997 html files); value-vs-storage contradiction found; calls.tsv has only CALLS-145..147 for CHAIN (+ LIB-052, STR-189), not 48 rows; no T1134 row-id range in row-ids.md.
- 2026-12-31 08:13 task-investigator: studies/T1134.md written (105 lines): 8 sections, 11 assumptions, 4 slices 9 h (S1 3.5, S2 2.5, S3 1.5, S4 1.5), 9 decisions; gate study submitted.
- 2026-12-31 08:14 task-investigator: PM decisions D1-D9 and row ids CALLS 1793-1810 recorded in studies/T1134.md sections 5-8 (D1 copy of identifiers in S1 for CALLS-145/STR-189; S2 other USING forms/refusals; T1134 = S1 3.5 h; S2/S3/S4 separate tasks later); brief corrected (rows, decisions, cut); Affected and assumptions updated (3,6,7,9,11 decided); resubmitted study gate (109 lines).

## Time
- 2026-12-31 08:03 → 2026-12-31 08:14 task-investigator (11 min)

## Result
Loop 0 study: studies/T1134.md (109 lines). Full CHAIN 9 h across 4 slices; T1134 = S1 core CHAIN + CHAINING header, 3.5 h, run+compiled+Java, rows CALLS 1793-1810 plus existing CALLS-145..147 and STR-189 (basic USING by reference with D1 value move included so those rows pass); S2 USING forms/refusals 2.5 h, S3 names/analysis 1.5 h, S4 open points/docs 1.5 h are separate tasks later. PM decisions D1-D9 closed and recorded; still to prove by feasibility-checker: assumptions 1, 2, 3 (D1 copy for identifiers in S1, implementable in three ways) and S1 3.5 h with three ways. Gate study submitted (round 2) 2026-12-31 08:14. No product code, no commit.

## Notes for others
- Row ids CALLS 1793-1810 registered in row-ids.md:251; brief's "48 rows" corrected to CALLS-145..147, STR-189, LIB-052 + 18 new rows; T0886 table rows "CHAIN of itself/contained/INTLEVEL" were not rows (S2).
- selfcheck/T1134-points.md does not exist yet (needed before design loop).
- Worktree /home/demo/Workspaces/koopa-rs-t1134 untouched (clean, no commits).
