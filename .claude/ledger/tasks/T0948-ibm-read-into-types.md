---
id: T0948
title: IBM - READ INTO of a record without VARYING follows the MOVE rules of the record's type
short: IBM READ INTO 的类型转换
state: running
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0948-into
branch: t0948-into
depends: [T0920]
claims: [crates/cobaltite-ir/src/files.rs, crates/cobaltite-java/src, design/files.md, design/cases/files.tsv, docs]
size: S
estimate_h: 3
progress: 30
actual_min: 46
batch: 302
---

## Brief

Found by the review of T0920 (its points 2, a and d).

1. Without `RECORD VARYING`, IBM `READ INTO` takes the record as characters (`length_read` branch, crates/cobaltite-ir/src/files.rs about line 1291): 9(3)V9 with 12.3 gives 123.00 in an edited item, S9(3)V9 COMP-3 stops with "not a valid number". READ in Enterprise COBOL 4.2 and 6.5 asks for the rules of MOVE. The `defect` row is written by T0920.
2. Several record descriptions which are not all alphanumeric, variable length, no VARYING: the pages ask for a group move, today the result is 00001234. Check the pages of each release first.
3. `contains("VARYING")` (files.rs about 1313 and 389) would also match a constant of such a name: try it, and take the clause from the tree.

Done: rows and programs for run, compiled and Java, old and new result told in docs/using (en, zh, ja).

## Log
- 2026-12-30 13:10 task-investigator: study: true in main, and Micro Focus with HOSTFD has it too (new): 123.00 for 12.3. Rule and table in studies/T0948.md; slice 1 (1.5 h) is ready, points written. Slice 2, several descriptions, 1.5 h. Priority: high because of Micro Focus.
- 2026-12-30 13:37 runtime-engineer: feasibility of my own (732 runs, Java, compiled: selfcheck/T0948-logs/design-*.log) and the four binding corrections. New: a GROUP record has the fault too (IBM, HOSTFD: 00012300, page and MOVE 0123 with spaces), so P2 does not hold for groups; IBM cuts a longer record to the description (p. 439); a number with decimals into X runs today and is refused by Table 51.
- 2026-12-30 13:48 runtime-engineer: design handed in, 633505258; docs tests 11 of 11. Code waits for the pass.
- 2026-12-30 14:02 runtime-engineer: design after return 1, 670ead4d7: all eight points; RETURN INTO is a defect row (SORT fills the records, no length left). New: a group record in GC goes wrong against cobc 3.2, row 1096. Docs tests 11 of 11.
- 2026-12-30 14:07 runtime-engineer: design after return 2, bf7b9c7ea: P15, rows 1119 to 1125, 1096 with RETURN INTO. Docs tests 11 of 11.

## Cases
design/cases/files.tsv FILES-1042 to 1125 in branch t0948-into; design: design/files.md, "INTO of a file with one record description".

## Time
- 2026-12-30 13:11 → 2026-12-30 13:48 (37 min) runtime-engineer, slice 1: feasibility and design
- 2026-12-30 13:56 → 2026-12-30 14:02 (6 min) runtime-engineer, design after return 1
- 2026-12-30 14:04 → 2026-12-30 14:07 (3 min) runtime-engineer, design after return 2
- 2026-12-30 14:11 → (open) runtime-engineer, code of slice 1

## Result

## Notes for others
