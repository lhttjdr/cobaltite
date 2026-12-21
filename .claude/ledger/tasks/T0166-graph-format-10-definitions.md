---
id: T0166
title: "Graph format 10: shared Definitions vertices replace REACHES fan-out (option C)"
owner: runtime-engineer
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0164]
claims: [crates/cobaltite-graph (data export), apps/cobaltite-cli graph tests and expected files, docs/{,zh/,ja/}graph-export.md, docs/{,zh/,ja/}performance.md, docs/ai-loop.md]
evidence: [tasks/done/T0156-reaches-output-format.md Result (option C; set ids from a hash of sorted writes; tests to pin)]
commits: []
updated: 2026-12-22
---

## Brief

User decision 2026-12-22: change the graph to format 10 with option C: write → Definitions set vertex → read, set ids from a hash of their sorted writes; no information lost. Follow the T0156 Result for the design and the tests a implementation must pin (equivalence with the old REACHES relation expanded, stable ids for incremental indexing, manifest/version bump). Bump the format version; document the two-hop query for the indexer in graph-export.md (en/zh/ja). Measure 10k/30k before/after (performance.md). The uncommitted prototype in koopa-rs-t0156-reaches-format may be reused, not merged as is.

## Time

## Log

- 2026-12-22 pm: created from the user decision

## Result

## Notes for others
