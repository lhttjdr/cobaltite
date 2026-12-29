---
id: T1096
title: $SET CONSTANT(N(3)) is refused though HRCDRHCDIR24 allows name and value in parentheses
short: MF：$SET CONSTANT 括号写法被拒绝
state: running
priority: high
size: S
estimate_h: 0.5
owner: grammar-engineer
worktree: ../koopa-rs-t1066-conditional
branch:
depends: [T1066]
claims: [crates/cobaltite-cobol]
progress: 60
batch: 295
---

## Brief

Found in the review of T1066: the message says 'which no page shows', but HRCDRHCDIR24 has the form with name and value together in parentheses. Accept, rows and test.

## Log

- 2026-12-29 11:10 Written in the worktree of T1066 on 103031575, uncommitted, neither built nor tested. Rows in the case table copy-replace. Needs a machine; the grammar change needs golden full, core, semantics and interp.

## Time

## Result

## Notes for others
