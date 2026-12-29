---
id: T0492
title: "UB: UDI002, grammar strict mode under the unspecified policy"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: dropped
worktree:
branch:
depends: T0361
claims: grammar strict-mode reporting, rules unspecified directives.toml (UDI002)
updated: 2026-12-30 04:24
---

## Brief

Left over from T0361 (tasks/T0361-ub-arith-display.md, Result/Open): UDI002: grammar strict mode has no policy. Move onto the central unspecified registry (literal decide("CODE"), refuse by default, tests at default and non-default level, Rust/Java/native equal, docs en/zh/ja, inventory).

## Time

## Log

- 2026-12-25 pm: created from the T0361 report.

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0494 (backlog check): crates/cobaltite-grammars/src/dialects.rs:1984; no UDI002 in crates; pinned by cobaltite-parser/tests/dialects.rs:4226
