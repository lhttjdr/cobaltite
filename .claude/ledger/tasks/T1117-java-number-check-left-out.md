---
id: T1117
title: Java goes on with 0 where run stops because an item holds no valid number (the check Java leaves out)
short: Java 缺少“无有效数字”检查，结果错误
state: planned
priority: high
size: S
estimate_h: 6
owner: java-engineer
worktree:
branch:
depends: [T0941]
claims: []
progress: 0
batch: 295
---

## Brief

About 50 lines of three_ways/differences.tsv have this cause, e.g. dataflow.rs::way_of_an_argument…#03e209bc (an item after RETURNING that is never set). Java goes on with 0 and exit 0, run stops. First see what T0941 and T0885 have done of it; then the check in the Java text wherever run has it, and the lines go.

## Log

## Time

## Result

## Notes for others
