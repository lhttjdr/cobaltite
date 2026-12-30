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
progress: 0
updated: 2026-12-30 13:04
---

## Brief

studies/found-2026-12-30.md section 2, No. 1; slices in studies/T1123.md. Lines 116 (part), 127 of found.md.
- From T1203 (2026-12-30): for RM/COBOL, GnuCOBOL and IBM the graph has no PASSES for RETURNING or GIVING of a CALL, even for an item of the called program itself, and says nothing about it (silent: high).
