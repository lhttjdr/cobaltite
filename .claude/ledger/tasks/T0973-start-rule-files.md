---
id: T0973
title: Start of cobaltite - rule files of all dialects and linking are most of what is left
short: 启动：规则文件与链接
state: planned
priority: medium
size: S
estimate_h: 3
owner: grammar-engineer
worktree:
branch:
depends: [T0956]
claims: [crates/cobaltite-rules loading]
progress: 0
batch: 294
---

## Brief

After T0956 a start takes 682 million instructions: 330 rule files, 267 linking. Measure first whether loading only the dialects a run needs is the smaller change; report to the PM before writing. Same results, count tests as in T0956.

## Log

## Time

## Result

## Notes for others
