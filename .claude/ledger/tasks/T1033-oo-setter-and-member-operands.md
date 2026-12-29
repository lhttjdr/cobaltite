---
id: T1033
title: Micro Focus: a SETTER after a GETTER with its own PROCEDURE DIVISION, and x(1)::y(2) in some statements, do not parse
short: MF：SETTER 与成员操作数不能解析
state: planned
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree:
branch:
depends: [T0965]
claims: [crates/cobaltite-grammars/kg]
progress: 0
batch: 294
---

## Brief

Found by T1026: a SETTER after a GETTER with a PROCEDURE DIVISION of its own does not parse; x(1)::y(2) does not parse in ACCEPT FROM DATE, INSPECT TALLYING, MULTIPLY BY, DIVIDE INTO GIVING and READ INTO. Check the pages (which operands may be a member reference), then every statement with an identifier operand. Diagram spec, golden full.

## Log

## Time

## Result

## Notes for others
