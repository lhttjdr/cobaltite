---
id: T0158
title: LSP: index::program_of walks parents instead of searching the tree (quadratic)
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0148]
claims: [crates/cobaltite-backend/src/index.rs program_of]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-22
---

## Brief

index::program_of searches the whole syntax tree for every CALL and EXEC SQL, quadratic. Walk up the parents (T0148 prototype: 30 s -> 0.16 s at 30k, same results). Add tests with nested programs and statements from copybooks copied with REPLACING; rerun tools/ai-loop/lsp_latency.py; update performance.md en/zh/ja.

## Time

## Log

- 2026-12-22 pm: created from T0148 recommendations

## Result

## Notes for others
