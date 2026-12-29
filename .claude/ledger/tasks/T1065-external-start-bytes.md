---
id: T1065
title: Start bytes of EXTERNAL records are a point
short: EXTERNAL 初值未定义
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1034]
claims: [crates/cobaltite-runtime (external), crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

HRLHLHPDF40R says the start value of an EXTERNAL record is undefined; run gives bytes 0 without a word. Register a point: raised when such an item is read before anything was stored in it, if that can be told; unguaranteed gives today's value.

## Log

## Time

## Result

## Notes for others
