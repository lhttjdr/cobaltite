---
id: T0978
title: Graph: WRITE clears the record area with FDCLEAR
short: 数据流：FDCLEAR 时 WRITE 清空记录
state: review
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0977]
claims: [crates/cobaltite-semantics]
progress: 95
commits: [38ecfff2d]
updated: 2026-12-29
batch: 294
---

## Brief

With FDCLEAR (HRCDRHCDIR35), also when DIALECT"ENTCOBOL" sets it, WRITE clears the record area; the graph lacks that write. Then take the lines of entcobol-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

- 2026-12-29 06:44 runtime-engineer: 38ecfff2d; tested at the tip of the branch, precheck ok

## Time

- in the line of T0959 from 06:14

## Result

WRITE with FDCLEAR writes all records of the file after it; not in SAME RECORD AREA; in SAME AREA (no word on the page) it may. DFL-431 to 437; line `fdclear` out of known.tsv.

## Notes for others
