---
id: T1242
title: "A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics"
short: "下标里的部分引用被当成字段本身的：另外 15 处"
state: running
priority: high
size: S
estimate_h: 3
depends: [T1196]
claims: []
progress: 0
batch: 303
updated: 2026-12-30 14:20
---

## Brief

Found by grep in T1196 (list in its task file), none tried. Table: each place x form x reader (check, lint, graph, run, compiled, Java). One function for the question.

## Log
- 2026-12-30 15:08 task-investigator: study written: studies/T1242.md, selfcheck/T1242-points.md, T1242-matrix.tsv (169 lines, 54 programs in 3 dialects). types.rs:536 makes run, compiled and Java refuse valid programs (ADD 1 TO T (FUNCTION NUMVAL (P (1:1)))) in MF, IBM and GC; 10 more places give false or lost findings, 5 have no effect. Estimate 3 h in two slices, after T1196.

## Time
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
