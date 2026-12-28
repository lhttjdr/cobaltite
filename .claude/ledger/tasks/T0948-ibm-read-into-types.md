---
id: T0948
title: IBM - READ INTO of a record without VARYING follows the MOVE rules of the record's type
short: IBM READ INTO 的类型转换
state: planned
priority: medium
owner: runtime-engineer
worktree: ../koopa-rs-t0948-ibm-read-into
branch: t0948-ibm-read-into
depends: [T0920]
claims: [crates/cobaltite-ir/src/files.rs, crates/cobaltite-java/src, design/files.md, design/cases/files.tsv, docs]
size: S
estimate_h: 2
progress: 0
---

## Brief

Found by the review of T0920 (its points 2, a and d).

1. Without `RECORD VARYING`, IBM `READ INTO` takes the record as characters (`length_read` branch, crates/cobaltite-ir/src/files.rs about line 1291): 9(3)V9 with 12.3 gives 123.00 in an edited item, S9(3)V9 COMP-3 stops with "not a valid number". READ in Enterprise COBOL 4.2 and 6.5 asks for the rules of MOVE. The `defect` row is written by T0920.
2. Several record descriptions which are not all alphanumeric, variable length, no VARYING: the pages ask for a group move, today the result is 00001234. Check the pages of each release first.
3. `contains("VARYING")` (files.rs about 1313 and 389) would also match a constant of such a name: try it, and take the clause from the tree.

Done: rows and programs for run, compiled and Java, old and new result told in docs/using (en, zh, ja).

## Log

## Time

## Result

## Notes for others
