---
id: T0236
title: "uses::analyze grows faster than the file (16/78/378 ms at 3k/10k/30k): walk the flow once, not per step"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.6
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0159]
claims: [crates/cobaltite-semantics/src/uses.rs]
evidence: [tasks/T0159-lsp-incremental-model.md Log and Result (profile at 10k/30k)]
commits: []
updated: 2026-12-23
---

## Brief

From T0159: after the resolve.rs fix, `uses::analyze` is the remaining superlinear phase of the LSP model build, because it walks the flow from each step that passes an item. Replace it with an algorithm linear in the flow (e.g. one dataflow pass), results identical (model hash in lsp_phases, as T0159 did), tests; before/after in docs/performance.md en/zh/ja. Profile first on the box.

## Time

## Log

- 2026-12-23 pm: created from T0159 Open.

## Result

## Notes for others
