---
id: T0436
title: "Graph/indexer JSON: withhold offsets and lengths at versions whose storage rules are not known"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0436-graph-export-storage-unknown
branch: t0436-graph-export-storage-unknown
depends: [T0425]
claims: [crates/cobaltite-graph/src/data.rs, crates/cobaltite-backend (graph)]
---

## Brief

The graph export (CobaltiteBackend::graph, cobaltite_graph data.rs "offset") still writes offsets and lengths at versions whose storage rules are not known; the indexer (priority 1) reads that JSON. After T0425 merges, use the same source (cobaltite_project::storage_unknown, Semantics.storage_unknown) so analyze/export/index omit offsets and lengths there and carry the reason (a field the indexer can read), with a test comparing MF:3.0 and MF:11.0 (HRLHLHPDF40Q as in T0425) and the JSON schema docs in en/zh/ja. Source: tasks/T0425-lsp-gui-storage-unchecked.md (Notes 05:13).

## Time
- 2026-12-25 06:31 → (open) runtime-engineer

## Log

- 2026-12-25 05:13 pm: created from T0425's note; high because the indexer consumes it.

- 2026-12-25 06:39 runtime-engineer: code+docs done (graph Source.storage_unknown; DataItem unknown storage-rules, Program storage_unknown, method ids G?; FORMAT 14; docs graph-export README + dialect-versions en/zh/ja); progress 60 (code+docs, tests pending). Running check + tests on EC2.
## Result

## Notes for others
- 2026-12-25 06:30 pm: dispatched, branched from T0425 tip c61865725 (ready-to-merge). Box up (approved round 06:18).
- 2026-12-25 06:38 pm: note from T0429 review: any new cobaltite_graph::Unit literal needs the warnings field once T0429 merges; graph_shared (backend lib.rs ~285-320) is touched by both.
