---
id: T0503
title: "MF 3.2 cobconfig: its own tuner list (Vol 2 ch 26) instead of 11.0's"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0503-mf32-tuner-list
branch: t0503-mf32-tuner-list
depends: T0243, T0499
claims: crates/cobaltite-runtime configuration.rs tuner tables, tests, docs/execution.md
---

## Brief

MF:3.2 still checks cobconfig against the 11.0 tuner list. Use the 3.2 list of System Reference Vol 2 (B2433-90044) ch 26: tuners unknown to 3.2 refused, 3.2-only tuners handled or refused as not yet, each with a test citing the page.
Standard checklist: refusals tested at their place; manual-silent behaviour as registered points (literal decide code); docs en/zh/ja; compile before committing.

## Time
- 2026-12-25 15:10 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0243 Result (Open).
- 2026-12-25 15:26 runtime-engineer: 3.2 list read (BB243390046.15153/19: 14 tunables; p.54 isam_block_size). configuration.rs: COBOL_32 table, tuner_of by edition, URR043 (no tunable of 3.2, >80 lines, long comment, leading-0 number), URR044 (4 unsettled non-defaults), Level10 reads both and refuses differences; policy plumbed to start() (interp/native lib.rs one arg each). EC2: runtime configuration:: 10/10, interp micro_focus_3_2_files 4/4 (+1 ignored runner). progress 60 (code+tests; docs, registry docs, check left).

## Result

## Notes for others
- 2026-12-25 15:10 pm: dispatched (main e293fbb5e).
