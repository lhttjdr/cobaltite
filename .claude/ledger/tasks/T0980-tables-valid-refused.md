---
id: T0980
title: Tables and SORT: valid forms refused or stopped
short: 表和排序：正确写法被拒绝
state: running
priority: high
size: S
estimate_h: 8
owner: runtime-engineer
worktree: ../koopa-rs-t0980-tables-valid-refused
branch: t0980-tables-valid-refused
depends: [T0979]
claims: [crates/cobaltite-semantics (layouts, subscripts), crates/cobaltite-interp (SORT)]
progress: 0
started: 2026-12-29 07:11
updated: 2026-12-29
batch: 294
---

## Brief

The other defect rows of design/cases/tables-sort.tsv: first TABLE-047 (item behind a variable-length table under NOODOSLIDE), 013 and 014 (subscript e(i * j)), 146, 148, 179, 194 (SD with RECORD VARYING DEPENDING ON), 125 (missing USING file: USE procedure). Then check, which does not report 18 programs the others refuse, and the forms Java says it does not support yet.

## Cases

Rows of design/cases/tables-sort.tsv; each is run, compiled and in Java by `table_cases`.

Step 1, subscripts and NOODOSLIDE:
- 013, 014, 186: a subscript which is an expression; steps keep their decimals, the result is cut.
- 047, 339, 261: NOODOSLIDE, an item behind the table: the group has all occurrences.
- 260: OCCURS DEPENDING ON in another one without ODOSLIDE: refused (GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6).
- new: subscript expression with a floating item, with `**`, and [GC] with decimals: each refused at its place.

Step 2, SORT:
- 146, 148, 179, 194: SD with RECORD VARYING DEPENDING ON: RELEASE takes the length from the item, RETURN sets it; also a qualified item.
- new: RELEASE with a length out of the range of the SD stops; GIVING to a file with a fixed length pads; [GC] stays refused.
- 125, 235, 236, 237: a file of USING or GIVING which cannot be opened performs its USE procedure (by file and by mode).
- 240: 16 in SORT-RETURN in that procedure ends the SORT.
- new: the procedure comes to its end without 16: stops, with what is not known; no USE procedure: stops as before.
- 241, 242, 243, 233: file SORT/MERGE in the declaratives, in an INPUT or OUTPUT PROCEDURE, a file twice in MERGE: refused by check and run. New: the same by PERFORM is not told by check, and stops when it runs.

Step 3: the other defect rows, check, Java forms (rows named here when they are taken up).

## Log

## Time

- 2026-12-29 07:11 → 07:35 runtime-engineer (reading and measuring, no machine; end approximate, then T1014)
- 2026-12-29 08:11 → (open) runtime-engineer (no machine)

## Result

## Notes for others
