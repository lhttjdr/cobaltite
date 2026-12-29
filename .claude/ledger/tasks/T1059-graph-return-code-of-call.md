---
id: T1059
title: Data flow - a CALL sets RETURN-CODE
short: 数据流：CALL 设置 RETURN-CODE
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T1021]
claims: [crates/cobaltite-semantics (data flow), crates/cobaltite-graph]
progress: 0
batch: 294
---

## Brief

From T1021 (row MLT-067 in tasks/T1021-*.md): the data flow of a CALL does not say that RETURN-CODE is set, neither for library routines nor for programs. Rule per dialect with its page, unknown where the program is not known, graph and lint tests.

## Log

## Time

- 2026-12-29 11:11 → 11:17 runtime-engineer: pages, measurements and design
- 2026-12-29 11:37 → (open) runtime-engineer

## Result

## Notes for others
