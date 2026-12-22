---
id: T0161
title: LSP: hover and completion (now -32601)
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0161-lsp-hover-completion
branch: t0161-lsp-hover-completion
depends: [T0148]
claims: [cobaltite-lsp handlers]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-23
---

## Brief

The server answers -32601 to hover and completion. Implement both from the semantic model; tests.

## Time

## Log

- 2026-12-22 pm: created from T0148 recommendations

## Result

## Notes for others
- 2026-12-23 pm: estimate 2 h raw x 0.8 = 1.6 h; dispatched (box down; write uncommitted, pre-review, test in the next box round with T0231). T0159 and T0161 run in parallel: T0161 reads the model through its existing API only, T0159 owns Worker::model/index_parsed.
