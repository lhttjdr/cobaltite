---
id: T1031
title: Graph: JSON and XML statements read the count item of a variable table
short: 图：JSON/XML 未记录计数项读取
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T0989]
claims: [crates/cobaltite-graph, crates/cobaltite-semantics]
progress: 0
batch: 294
---

## Brief

JOD-035: the graph does not show the item of DEPENDING ON as read by JSON GENERATE, JSON PARSE and XML GENERATE. Rows first; look at the other statements with a group that holds such a table (MOVE, DISPLAY, WRITE, CALL USING, SORT) in the same go.

## Log

## Time

## Result

## Notes for others
