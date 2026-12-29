---
id: T1033
title: Micro Focus: a SETTER after a GETTER with its own PROCEDURE DIVISION, and x(1)::y(2) in some statements, do not parse
short: MF：SETTER 与成员操作数不能解析
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t1033-setter
branch: t1033-setter-members
depends: [T0965]
claims: [crates/cobaltite-grammars/kg]
progress: 0
batch: 295
---

## Brief

Found by T1026: a SETTER after a GETTER with a PROCEDURE DIVISION of its own does not parse; x(1)::y(2) does not parse in ACCEPT FROM DATE, INSPECT TALLYING, MULTIPLY BY, DIVIDE INTO GIVING and READ INTO. Check the pages (which operands may be a member reference), then every statement with an identifier operand. Diagram spec, golden full.

## Log

## Time
- 2026-12-29 11:41 → (open) runtime-engineer

## Result

## Notes for others
