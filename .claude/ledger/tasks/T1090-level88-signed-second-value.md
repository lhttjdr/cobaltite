---
id: T1090
title: Level 88 VALUE 1 -1 is read as a subtraction: valid code refused, and check says nothing
short: 条件名 VALUE 1 -1 被读成减法
state: planned
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree:
branch:
depends: [[T0916]]
claims: [[crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-semantics]]
progress: 0
batch: 295
---

## Brief

Found in T0916: two literals 1 and -1 after VALUE of a level 88 are read as the expression 1 - 1 in Micro Focus (constant expressions). Page of the VALUE clause and of constant expressions first: how are two literals told from an expression, by the space? All dialects; run, compiled, Java, check; golden.

## Log

## Time

## Result

## Notes for others
