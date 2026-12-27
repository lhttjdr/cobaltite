---
id: T0828
title: analyze (indexer), the language server and the desktop application take WITH DATA from the other sources
state: running
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0827]
claims: [crates/cobaltite-backend/src/semantics.rs]
commits: []
---

## Brief

Report of T0827: crates/cobaltite-backend/src/semantics.rs:28 has no WITH DATA step. See who uses it (language server, desktop), and use what T0827 made for `check`, so that an editor shows the same diagnostics as `check --project`. Tests in the language server. The same holds for `analyze`: data flow of inherited items is missing in the graph of the indexer; the superclass sources must then go into the incremental key.

## Time

- 2026-12-27 13:04 → (open) runtime-engineer

## Log

- 2026-12-27 11:57 pm: created from the report of T0827.

## Result

## Notes for others
