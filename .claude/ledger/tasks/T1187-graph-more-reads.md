---
id: T1187
title: "Data flow graph: slices 4, 5, 6 and 9 of T1123, actual length of IBM groups"
short: "数据流图：表移动、RETURNING、SORT 等漏读写"
state: running
priority: high
size: M
estimate_h: 6
depends: []
claims: []
batch: 304
progress: 10
updated: 2026-12-30 18:25
---

## Brief

studies/found-2026-12-30.md section 2, No. 1; slices in studies/T1123.md. Lines 116 (part), 127 of found.md.
- From T1203 (2026-12-30): for RM/COBOL, GnuCOBOL and IBM the graph has no PASSES for RETURNING or GIVING of a CALL, even for an item of the called program itself, and says nothing about it (silent: high).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:25 task-investigator (T1187 and T1191 in one session, 13 min in all)

## Log

- 2026-12-30 18:25: study in studies/T1187.md, 311 forms tried (selfcheck/T1187-matrix.tsv); 7 silent causes, 38 forms with `any`; one root for the forms (`decided` in uses.rs), none for RETURNING, counts and debugging; 6 slices, 9 h against 6; draft of the points. Found: header GIVING alone (not MF) gives a false PASSES and a false problem of check.
