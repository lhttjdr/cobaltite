---
id: T0219
title: Cache rules and cobol.dir per project (indexer cost per file), invalidated on change
owner: runtime-engineer
priority: 1
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0219-project-settings-cache
branch: t0219-project-settings-cache
depends: [T0208]
claims: [crates/cobaltite-project/src/lib.rs (settings_for, syntax_of, rules_of, outside_directives), crates/cobaltite-backend session options]
evidence: [T0208 reviews 2026-12-22]
commits: []
updated: 2026-12-22
---

## Brief
Since T0208, the project loads the rules and reads cobol.dir/COBDIR for every file whose settings it builds (settings_for, backend options()). For the AI indexer that runs over many programs (docs/ai-loop.md, priority 1) this is a per-file cost. Cache per project keyed by the content hashes (or mtime+size) of the rule files, cobol.dir, cobopt and COBOPT env, so the LSP/GUI still see edits; the incremental index key must also include them (check what the indexer key already hashes). Measure before/after on a project of many files. Tests: a change to cobol.dir is seen on the next call; no change → no re-read.

## Time

## Log

## Result

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
