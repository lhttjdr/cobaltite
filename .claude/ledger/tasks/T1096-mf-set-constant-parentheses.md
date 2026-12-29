---
id: T1096
title: $SET CONSTANT(N(3)) is refused though HRCDRHCDIR24 allows name and value in parentheses
short: MF：$SET CONSTANT 括号写法被拒绝
state: planned
priority: high
size: S
estimate_h: 0.5
owner: grammar-engineer
worktree:
branch:
depends: [T1066]
claims: [crates/cobaltite-cobol]
progress: 0
batch: 295
---

## Brief

Found in the review of T1066: the message says 'which no page shows', but HRCDRHCDIR24 has the form with name and value together in parentheses. Accept, rows and test.

## Log

## Time

## Result

## Notes for others
