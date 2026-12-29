---
id: T1116
title: Java: with NOBOUND NOBOUNDOPT a subscript beyond the table stops, run reaches the rest of the record
short: Java：NOBOUND 时下标越界处理与 run 不同
state: running
priority: high
size: S
estimate_h: 1.5
owner: java-engineer
worktree:
branch:
depends: [T0994]
claims: []
progress: 0
batch: 295
---

## Brief

Found by three_ways of batch 294 (graph_cases.rs::subscripts_outside_their_table#f5b9ca17, a line in differences.tsv). Java must do what run does, with rows.

## Log

## Time

- 2026-12-29 12:10 → … java-engineer (T0994 moved to f206bc639 first)

## Result

## Notes for others
