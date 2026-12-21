---
id: T0159
title: LSP: rebuild the semantic model only for what changed
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0148]
claims: [cobaltite-backend Worker::model / index_parsed]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-22
---

## Brief

After T0158 the model rebuild is 43% of edit latency at 10k and 62% at 30k. Design and implement an incremental model (per program/unit, keyed like the indexer's hashes), with tests that results equal a full rebuild.

## Time

## Log

- 2026-12-22 pm: created from T0148 recommendations

## Result

## Notes for others
