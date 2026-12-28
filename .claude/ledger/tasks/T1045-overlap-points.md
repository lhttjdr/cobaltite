---
id: T1045
title: Overlapping storage in STRING, UNSTRING, INSPECT, INITIALIZE and IBM MOVE: both vendors call the result undefined, run gives one without a word
short: 重叠存储：结果未定义的语句
state: planned
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T1030, T1046]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-java, crates/cobaltite-llvm]
progress: 0
batch: 294
---

## Brief

Part B of the table in tasks/T1030-*.md (19 rows). Undefined by the page is a registered point: refused by default, a level that takes the value of run. Raised only where the parts really overlap, before anything is changed; the same in run, compiled and Java. It stops programs that run today: Affected, guide with a tested example.

## Log

## Time

## Result

## Notes for others
