---
id: T0145
title: "Graph: REACHES grows with the cube of program size (30k lines: 509 s, 12.3 GB for two programs)"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
started: 2026-12-22 03:00
state: running
worktree: ../koopa-rs-t0145-graph-reaches
branch: t0145-graph-reaches
depends: [T0113]
claims: [crates/cobaltite-graph/src/data.rs reaches and its tests, docs/{,zh/,ja/}performance.md graph paragraph]
evidence: [T0113 984559b57: docs/ai-loop.md "Is reparsing the bottleneck?", tools/ai-loop/report/measure.md; 57% CPU in cobaltite_graph::data::reaches at 10k lines]
commits: []
updated: 2026-12-22 03:00
---
## Brief

T0113 measured the graph unit at 0.32 s / 8.8 s / 509 s for 3k / 10k / 30k-line programs; `analyze` of two 30k programs takes 533 s and 12.3 GB. Make REACHES (reaching definitions) scale: a standard worklist data-flow over the CFG with bit sets per block, or similar; the output (golden graph JSON) must stay byte for byte the same. Measure with tools/ai-loop/measure.py and crates/cobaltite-backend/examples/loop_phases.rs (from branch t0113-reparse-measure, 984559b57; branch from it). Done: same golden output, cli graph tests and graph crate tests green, before/after numbers in performance.md en/zh/ja, 0 new warnings, committed.

## Time
- 2026-12-22 03:00 → (open) runtime-engineer

## Log
- 2026-12-22 03:00 runtime-engineer: started; worktree ../koopa-rs-t0145-graph-reaches from 984559b57
- 2026-12-22 03:25 runtime-engineer: reaches rewritten (uncommitted): writes ordered by storage (program, record root after REDEFINES) and preorder span, so a storage is a bit range and a whole-item kill is a sub-range; sparse gen/kill; RPO priority worklist; reads scan only their storage's range; share_storage cached. analyze (release, EC2) 3k×8 2.14→2.03 s, 10k×8 16.96→10.24 s, 30k×2 533 (T0113)→43.3 s, 10.1 GB; graph output of 3k and 10k byte-identical to the old binary (only manifest binary hash/keys differ). perf 30k: reaches 4%, deflate 16%, rest JSON/output writing. loop_phases graph unit 3k ~190 ms (was 323), 10k ~2.0 s (was 8.8). progress 60 (code + equivalence done; tests, docs, commit left)

## Result

## Notes for others
