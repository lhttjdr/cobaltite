---
id: T0159
title: LSP: rebuild the semantic model only for what changed
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0159-lsp-incremental-model
branch: t0159-lsp-incremental-model
depends: [T0148]
claims: [cobaltite-backend Worker::model / index_parsed]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-23
---

## Brief

After T0158 the model rebuild is 43% of edit latency at 10k and 62% at 30k. Design and implement an incremental model (per program/unit, keyed like the indexer's hashes), with tests that results equal a full rebuild.

## Time

## Log

- 2026-12-22 pm: created from T0148 recommendations

## Result

## Notes for others

- From T0158 review (tasks/T0158-lsp-program-of.md Log 04:42): add Owners tests for calls started by CICS (by_cics), OO classes/methods and declaratives; reword performance.md:80 (en/zh/ja) so the unit test, not the uncommitted old lsp_phases, is the evidence; call() still scans every call per CALL (small).
- 2026-12-23 pm: estimate 2 h raw x 0.8 = 1.6 h; dispatched (box down; write uncommitted, pre-review, test in the next box round with T0231). T0159 and T0161 run in parallel: T0161 reads the model through its existing API only, T0159 owns Worker::model/index_parsed.
