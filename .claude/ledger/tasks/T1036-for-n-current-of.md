---
id: T1036
title: Pro*COBOL: FOR :n UPDATE or DELETE ... WHERE CURRENT OF
short: Pro*COBOL：FOR 与 CURRENT OF 并用
state: planned
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [[T1028]]
claims: [[crates/cobaltite-description, crates/cobaltite-java]]
progress: 0
batch: 294
---

## Brief

Page 7-13 calls FOR :n UPDATE ... WHERE CURRENT OF invalid. With scalar host variables to_database.rs seems to drop the FOR (without_for) and to execute the statement once. Look whether it is refused earlier; if not, refuse it as the page says, in run, compiled and Java, with rows, tests and Affected in the guide (en, zh, ja). Look at the other statements where the guides forbid FOR as well.

## Log

## Time

## Result

## Notes for others
