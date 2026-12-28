---
id: T1004
title: Micro Focus - VALUE ZERO of an edited item and of its level 88: IF is false after SET
short: MF：编辑项的 VALUE ZERO
state: planned
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: [T0916]
claims: [VALUE and level 88 in cobaltite-ir, java]
progress: 0
batch: 294
---

## Brief

SET of a level 88 with VALUE ZERO (the word) of a numeric-edited item puts the edited zero in, the condition compares with zeros, so IF can be false after SET. HRLHLHPDF40R speaks of numeric literals only: search for ZERO as the figurative constant in VALUE of an edited item, then rule or registered point. After that check on INITIALIZE REPLACING, where only run, compile and java warn (T0916).

## Log

## Time

## Result

## Notes for others
