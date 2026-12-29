---
id: T1161
title: Graph: a CALL is joined to a program contained in another file, which only its container can call
short: 图：CALL 错连到别的文件里的嵌套程序
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1161-graph-calls
branch: t1161-graph-calls
depends: []
claims: []
progress: 0
batch: 299
---

## Brief

crates/cobaltite-graph/src/calls.rs:443, is_there :580. HRLHLHCLANU008: only its container (COMMON: also programs in it) can name it. CALL "inn", INN inside OUTER of another file: run says there is no program, the graph joins it to OUTER/INN. Found by the code review of T1017, whose summary needs the same scope: use one function.

## Log

## Time
- 2026-12-30 07:43 → (open) runtime-engineer

## Result

## Notes for others
