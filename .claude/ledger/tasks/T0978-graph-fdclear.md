---
id: T0978
title: Graph: WRITE clears the record area with FDCLEAR
short: 数据流：FDCLEAR 时 WRITE 清空记录
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0977]
claims: [crates/cobaltite-semantics]
progress: 0
batch: 294
---

## Brief

With FDCLEAR (HRCDRHCDIR35), also when DIALECT"ENTCOBOL" sets it, WRITE clears the record area; the graph lacks that write. Then take the lines of entcobol-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

## Time

## Result

## Notes for others
