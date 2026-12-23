---
id: T0375
title: "UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED"
owner: runtime-engineer
priority: medium
size: L
estimate_h: 8.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0375-ub-run-accessors
branch: t0375-ub-run-accessors
depends: T0360
claims: crates/cobaltite-rules/src/run.rs and its ~1,160 readers
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part B). Option fields get accessor functions asking decide(); SELDOM_NEEDED goes.

## Time

## Log

- 2026-12-24 pm: split from T0360.

## Result

## Notes for others
