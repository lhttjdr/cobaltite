---
id: T1053
title: OpenESQL: forms whose result the page gives are refused: second OPEN, FETCH of an unopened cursor, NULL without an indicator, EXECUTE IMMEDIATE returning rows
short: OpenESQL：有结果却被拒绝的写法
state: planned
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree:
branch:
depends: [T1051]
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 0
batch: 294
---

## Brief

Defect 5 of the audit T0901. The guide (three languages) and tests say that the page is silent on the second OPEN: wrong. Decision of the PM: a wrong column count and too long a text stay checks of the description, as they are mistakes in the answers the user wrote.

## Log

## Time

## Result

## Notes for others
