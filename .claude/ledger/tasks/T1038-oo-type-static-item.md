---
id: T1038
title: Micro Focus classes: run refuses TYPE C::N and C::T(2)
short: MF 类：带 TYPE 或下标的静态项
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1038-type-static
branch: t1038-type-static
depends: [T1032]
claims: [crates/cobaltite-ir, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

GUID-CF8F85BD allows TYPE C::N and a subscripted C::T(2); run refuses both. Also DFL-549: STATIC items of another class in the same file are told as member and not resolved. Rows and tests for run, compile and Java; the grammar part of x(1)::y(2) is T1033.

## Log

## Time

- 2026-12-29 08:16 → (open) runtime-engineer

## Result

## Notes for others
