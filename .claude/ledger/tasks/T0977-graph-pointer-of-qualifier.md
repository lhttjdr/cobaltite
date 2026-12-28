---
id: T0977
title: Graph and check: the pointer before :: (P1::F1) counts as read
short: 数据流：P1::F1 的指针没算作读取
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0959]
claims: [crates/cobaltite-semantics/src/uses.rs]
progress: 0
batch: 294
---

## Brief

visit in crates/cobaltite-semantics/src/uses.rs skips qualifiers, so the pointer before :: is never counted as read, in any statement; check uses it too (never used, never given a value). Then take the line of giving-dereferenced-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

## Time

## Result

## Notes for others
