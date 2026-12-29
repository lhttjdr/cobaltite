---
id: T1059
title: Data flow - a CALL sets RETURN-CODE
short: 数据流：CALL 设置 RETURN-CODE
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1021]
claims: [crates/cobaltite-semantics (data flow), crates/cobaltite-graph]
progress: 0
batch: 294
---

## Brief

From T1021 (row MLT-067 in tasks/T1021-*.md): the data flow of a CALL does not say that RETURN-CODE is set, neither for library routines nor for programs. Rule per dialect with its page, unknown where the program is not known, graph and lint tests.

## Log

## Time

## Result

## Notes for others
