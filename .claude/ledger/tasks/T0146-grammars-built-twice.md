---
id: T0146
title: "check/lint --project build the grammars twice (cmd_semantic and each thread's Session::default)"
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0146-grammars-once
branch: t0146-grammars-once
depends: [T0113, T0123]
claims: [apps/cobaltite-cli/src/main.rs cmd_semantic, apps/cobaltite-cli/src/reading.rs Session setup]
evidence: [T0113 984559b57 Result: 0.34 s of a 1.08 s check of a 3k program; 4.5 GB for 64 programs]
commits: []
updated: 2026-12-22
---
## Brief

`check`/`lint` with `--project` build the grammars once in `cmd_semantic` (apps/cobaltite-cli/src/main.rs) and again in `Session::default()` of each thread in reading.rs. Share one built grammar set (read-only, across threads). Starts after T0123 (which edits main.rs and reading.rs) is merged. Done: related cli tests green, before/after time and memory in performance.md en/zh/ja, 0 new warnings, committed.

## Time

## Log

## Result

## Notes for others
