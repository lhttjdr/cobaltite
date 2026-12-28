---
id: T1040
title: Pro*COBOL: the ROWID for CURRENT OF is not kept per runtime context
short: Pro*COBOL：多个上下文时的 CURRENT OF
state: planned
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [T1028]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

current_rows is one for the program, by cursor name. With several runtime contexts the UPDATE or DELETE ... WHERE CURRENT OF may take the row of another context: a silent wrong change. Page, rows, tests with two contexts, Rust and Java.

## Log

## Time

## Result

## Notes for others
