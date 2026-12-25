---
id: T0528
title: "Register the manual-silent 11.0 cobconfig Default refusals (inventory UDI053-058) as points"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0527-mf32-key-check
branch: t0527-mf32-key-check
depends: T0503
claims: crates/cobaltite-runtime configuration.rs (11.0 parse_line refusals), crates/cobaltite-rules/unspecified/run.toml, docs/unspecified-behaviour.md
---

## Brief

T0503 made the unspecified policy reach configuration::parse_line. The 11.0 cobconfig "Default" refusals that rest on manual silence (inventory rows UDI053-058, docs/unspecified-inventory.tsv) are still plain refusals. Register each as a point with a literal decide at its place, tests at default and a non-default level, docs en/zh/ja. Source: tasks/T0503-mf32-cobconfig-tuners.md (Result, Open).

## Time

## Log

- 2026-12-25 pm: created from T0503 report.

## Result

## Notes for others
- 2026-12-25 16:21 pm: dispatched with T0527, same agent and branch, after it. Also add the missing URR043/URR044 rows to docs/unspecified-inventory.tsv and the URR count (batch 264 note).
