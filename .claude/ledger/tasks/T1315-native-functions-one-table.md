---
id: T1315
title: Native functions called from generated LLVM: one table of names and argument types
short: 编译：运行库函数的参数表只写一处
state: todo
priority: medium
size: M
estimate_h: 10
owner: -
worktree:
branch:
depends: [T1304]
claims: []
progress: 0
batch: -
---

## Brief

emit.rs calls about 275 functions of cobaltite-native by name; no compiler checks the arguments (delivery 306 broke at cbl_move_to with one argument more). One table of name and types from which both sides are made or checked. In slices. From T1304 point 3.

## Log

## Time

## Result

## Notes for others
