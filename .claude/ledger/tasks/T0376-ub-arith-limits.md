---
id: T0376
title: "UB: split is_limited/is_exact reads outside arithmetic from run.arithmetic"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0376-ub-arith-limits
branch: t0376-ub-arith-limits
depends: T0360, T0375
claims: rules run.rs arithmetic, ir environment.rs/lower.rs/operands.rs/national.rs, runtime calls.rs, interp lib.rs
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part C). Reads of precision/is_limited outside arithmetic (see T0040 review) get their own rule or UB point.

## Time

## Log

- 2026-12-24 pm: split from T0360.

## Result

## Notes for others
