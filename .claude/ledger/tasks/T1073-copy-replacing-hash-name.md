---
id: T1073
title: Micro Focus: COPY ... REPLACING pfx BY #pid is refused
short: MF：COPY REPLACING 换成 #名字被拒
state: running
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: ../koopa-rs-t1066-conditional
branch:
depends: [T1057]
claims: [crates/cobaltite-cobol (COPY, REPLACE)]
progress: 60
batch: 295
---

## Brief

Valid code refused: a data name with a # in front is accepted by T1057, but not as an operand of COPY REPLACING. See Notes of tasks/T1057-*.md. T1067 (REPLACE) changes the same place: look at it first.

## Log

- 2026-12-29 11:10 Written in the worktree of T1066 on 103031575, uncommitted, neither built nor tested. Rows in the case table copy-replace. Needs a machine; the grammar change needs golden full, core, semantics and interp.

## Time

## Result

## Notes for others
