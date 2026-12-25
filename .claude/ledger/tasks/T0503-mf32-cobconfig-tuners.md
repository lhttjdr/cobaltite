---
id: T0503
title: "MF 3.2 cobconfig: its own tuner list (Vol 2 ch 26) instead of 11.0's"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0243, T0499
claims: crates/cobaltite-runtime configuration.rs tuner tables, tests, docs/execution.md
---

## Brief

MF:3.2 still checks cobconfig against the 11.0 tuner list. Use the 3.2 list of System Reference Vol 2 (B2433-90044) ch 26: tuners unknown to 3.2 refused, 3.2-only tuners handled or refused as not yet, each with a test citing the page.
Standard checklist: refusals tested at their place; manual-silent behaviour as registered points (literal decide code); docs en/zh/ja; compile before committing.

## Time

## Log

- 2026-12-25 pm: created from T0243 Result (Open).

## Result

## Notes for others
