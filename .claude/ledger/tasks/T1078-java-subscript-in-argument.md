---
id: T1078
title: Java: a subscript out of range in an argument of CALL that the called program does not use
short: Java：CALL 参数下标越界未检查
state: planned
priority: high
size: S
estimate_h: 1.5
owner: java-engineer
worktree:
branch:
depends: [T1041]
claims: [crates/cobaltite-java]
progress: 0
batch: 295
---

## Brief

Found in the review of T1041: whether run and compiled programs stop for a subscript out of range in an argument that the called program never touches, and Java too, was not looked at. Compare the three ways, take the page (BOUND), add rows to design/cases of the calls and tests.

## Log

## Time

## Result

## Notes for others
