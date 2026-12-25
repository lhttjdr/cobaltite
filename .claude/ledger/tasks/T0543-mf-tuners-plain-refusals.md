---
id: T0543
title: "MF 11.0 cobconfig: acu_library, ansi_input_mode, arguments_are_initial, screen_cols, screen_lines are plain refusals"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0527
claims: crates/cobaltite-runtime configuration.rs, run.toml, docs/execution.md, unspecified-behaviour.md
---

## Brief

From T0527/T0528 (tasks/T0528-register-udi053-058.md, Open): five 11.0 tuners are refused without a registered point. For each, find what the 11.0 pages say; implement it, refuse as "not yet" with a page, or register a point (URR051+) with a literal decide, tested at default and non-default level. Docs en/zh/ja. Start after T0527/T0528 are merged.

## Time

## Log

- 2026-12-25 pm: created from T0528 report.

## Result

## Notes for others
- 2026-12-25 16:58 pm: from T0527 review: also register the MF 3.2 isam_open_key_check=FALSE key-mismatch refusal and the NOKEYCHECK refusal (unchecked_keys_text) as points (no value possible: refused at every level), with inventory rows. MF:10 FALSE stays plain (missing fact is the product).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0543-mf-tuners. URR051 onward free.
