---
id: T1071
title: Lint: MOVE or COMPUTE without ROUNDED from floating point to an item with decimals
short: lint：浮点转小数会截断
state: todo
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [T1003]
claims: [crates/cobaltite-lint]
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

A MOVE of COMP-1/COMP-2 and a COMPUTE without ROUNDED cut the exact binary value (2.3 becomes 2.29, prwrit.htm Avoiding Data Inaccuracies). A note naming the item and the way out, COMPUTE ROUNDED. Only where the receiver has decimals or the source may have them. Code of the MOV/SIZ theme, never reused; guide in en, zh, ja.

## Log

## Time

## Result

## Notes for others
