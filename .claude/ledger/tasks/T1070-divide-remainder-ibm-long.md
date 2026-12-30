---
id: T1070
title: IBM: DIVIDE with REMAINDER where the quotient has more than 30 digits - run cuts, Java does not
short: IBM：超长商的 REMAINDER
state: running
priority: medium
size: S
estimate_h: 1.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1070-t1089
branch: t1070-t1089
depends: [T0942]
claims: [crates/cobaltite-java]
progress: 0
batch: 302
---

## Brief

Found by reading in T0942 (Notes for others). Settle by the IBM page on intermediate results, make run, compiled and Java equal. Also there: REWRITE of a relative file opened I-O with a record shorter than the shortest one gives 44 in all ways, cobc 3.2 gives 00: for the GC dialects correct it by the measurement.

## Log
- 2026-12-30 13:10 task-investigator: study: true in main, only Java is wrong. 1.5 h, points written. The REWRITE of GC is 00 only for OCCURS DEPENDING ON out of its range: a line for found.md. studies/T1070.md.

## Time
- 2026-12-30 13:11 → (open) java-engineer

## Result

## Notes for others
