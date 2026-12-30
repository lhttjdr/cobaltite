---
id: T1187
title: "Data flow graph: slices 4, 5, 6 and 9 of T1123, actual length of IBM groups"
short: "数据流图：表移动、RETURNING、SORT 等漏读写"
state: running
priority: high
size: M
estimate_h: 5.5
depends: []
claims: []
batch: 304
branch: t1187-graph
progress: 30
updated: 2026-12-30 19:21
---

## Brief

studies/found-2026-12-30.md section 2, No. 1; slices in studies/T1123.md. Lines 116 (part), 127 of found.md.
- From T1203 (2026-12-30): for RM/COBOL, GnuCOBOL and IBM the graph has no PASSES for RETURNING or GIVING of a CALL, even for an item of the called program itself, and says nothing about it (silent: high).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:25 task-investigator (T1187 and T1191 in one session, 13 min in all)
- 2026-12-30 18:26 → 2026-12-30 18:48 feasibility-checker and design (T1187 and T1191 in one session)
- 2026-12-30 18:54 → 2026-12-30 19:08 design, return 1 (T1187 and T1191 in one session)
- 2026-12-30 19:11 → 2026-12-30 19:19 design, return 2 (with T1268)
- 2026-12-30 19:21 → (open) semantics-engineer (code)

## Log

- 2026-12-30 18:25: study in studies/T1187.md, 311 forms tried (selfcheck/T1187-matrix.tsv); 7 silent causes, 38 forms with `any`; one root for the forms (`decided` in uses.rs), none for RETURNING, counts and debugging; 6 slices, 9 h against 6; draft of the points. Found: header GIVING alone (not MF) gives a false PASSES and a false problem of check.
- 2026-12-30 18:48: study checked (section 12 of the study: 1 assumption refuted, 2 open) and passed; design of slices 1, 4 and 3 in 9ba84f44b (t1187-graph): returning-item-flow.md, dataflow.md, reads.md; 68 rows; points corrected (P1 to P20). Hours for the code: 2 + 4 + 3. Known: 740 places of names in the grammar, so forms.tsv needs a list of open places.
- 2026-12-30 19:08: return answered in f74d80be7: P21 to P27; new reason `form`, DFL-1027 to 1041, RDS-020 to 024, matrix 1059 cells. The places are 547, of which about 260 stay open and are told. Submitted again.
- 2026-12-30 19:15: return 2 answered in d630cc8a7: cut to slices 1 and 3; P29 (DFL-1042 to 1049); reads.md is as in the batch. Submitted again.
- 2026-12-30 19:21 semantics-engineer: code of slices 1 and 3 started; no pool machine is up.
