---
id: T0981
title: Graph: object data written in one method and read in another
short: 数据流：对象数据跨方法
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0981-graph-object-data
branch: t0981-graph-object-data
depends: [T0879]
claims: [crates/cobaltite-graph (shared.rs)]
progress: 0
batch: 294
---

## Brief

Doubt of the review of T0879: object data (OBJECT-STORAGE, WORKING-STORAGE of OBJECT) written in one method and read in another seems to have no edge and no word in unknown, as only GLOBAL and EXTERNAL are shared. Confirm with a program, then an edge or a reason.

## Log

## Time

- 2026-12-29 07:21 → (open) runtime-engineer

## Result

## Notes for others
