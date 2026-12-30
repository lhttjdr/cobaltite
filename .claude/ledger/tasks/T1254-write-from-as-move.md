---
id: T1254
title: "WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", check_moved, cut_comp_5)"
short: "Micro Focus：WRITE FROM 与普通 MOVE 不一致"
state: running
priority: high
size: S
estimate_h: 2
depends: [T0948]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 17:03
---

## Brief

Found by reading in T0948; not tried. Same proof as into_moves.rs: FROM against MOVE and WRITE, for each record, sender and directive, in the three ways.
