---
id: T1073
title: Micro Focus: COPY ... REPLACING pfx BY #pid is refused
short: MF：COPY REPLACING 换成 #名字被拒
state: planned
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: [T1057]
claims: [crates/cobaltite-cobol (COPY, REPLACE)]
progress: 0
batch: 295
---

## Brief

Valid code refused: a data name with a # in front is accepted by T1057, but not as an operand of COPY REPLACING. See Notes of tasks/T1057-*.md. T1067 (REPLACE) changes the same place: look at it first.

## Log

## Time

## Result

## Notes for others
