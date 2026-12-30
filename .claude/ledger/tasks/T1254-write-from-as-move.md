---
id: T1254
title: "WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", check_moved, cut_comp_5)"
short: "Micro Focus：WRITE FROM 与普通 MOVE 不一致"
state: running
priority: high
size: S
estimate_h: 5
depends: [T0948]
claims: []
batch: 304
progress: 15
updated: 2026-12-30 18:49
---

## Brief

Found by reading in T0948; not tried. Same proof as into_moves.rs: FROM against MOVE and WRITE, for each record, sender and directive, in the three ways.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1254.md, points, matrix. FROM leaves out more than the brief says: the table of MOVE (IBM, MF, GC; nothing in check), index, object reference; bits and DBCS literals are refused though valid. New size 5 h in 3 slices. T1226 first (the same line of record_of). Handed in at the gate, 18:52.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
