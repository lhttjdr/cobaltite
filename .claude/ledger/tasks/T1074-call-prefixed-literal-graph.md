---
id: T1074
title: Graph and check: CALL of a literal with a prefix (c"SUB", X"..", Z"..") has no program name
short: 图：带前缀字面量的 CALL 没有程序名
state: planned
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: [T0965]
claims: [crates/cobaltite-semantics/src/calls.rs]
progress: 0
batch: 295
---

## Brief

calls::unquoted does not know the prefixes C, X, Z: run calls the program, the graph and check do not tell its name. Tell it, or say unknown. Rows and tests; the X"91" kind of library numbers must stay as it is.

## Log

## Time

## Result

## Notes for others
