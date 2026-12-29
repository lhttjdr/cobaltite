---
id: T1088
title: EXECUTE IMMEDIATE of a block with one host table for a parameter IN and one OUT is refused with a false message
short: Pro*COBOL：数组同时作 IN/OUT 参数被拒绝
state: planned
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree:
branch:
depends: [[T0934]]
claims: [[crates/cobaltite-description/src/sql.rs]]
progress: 0
batch: 295
---

## Brief

PST-274: the scalar form runs, the table form is refused, and the message says the block gave two values, which is not so there. Ask the database for the modes of tables or word the refusal truly; row and Oracle test.

## Log

## Time

## Result

## Notes for others
