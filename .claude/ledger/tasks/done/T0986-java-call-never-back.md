---
id: T0986
title: Java: a statement after a CALL which never comes back
short: Java：CALL 不返回后的语句
state: dropped
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: [T0953]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Defect 17 of the audit T0869 (tasks/T0869, Defects); 8 lines of apps/cobaltite-cli/tests/three_ways/differences.tsv carry it. Correct, take the lines out.

## Log

## Time

## Result

## Notes for others

### PM, 2026-12-29

Nothing left to do: the 8 lines of its cause no longer differ since batch 292, and three_ways in full is green on 2649ae5f0 without them.
