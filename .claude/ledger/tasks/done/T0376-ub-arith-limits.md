---
id: T0376
title: "UB: split is_limited/is_exact reads outside arithmetic from run.arithmetic"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: dropped
worktree: ../koopa-rs-t0376-ub-arith-limits
branch: t0376-ub-arith-limits
depends: T0360, T0375
claims: rules run.rs arithmetic, ir environment.rs/lower.rs/operands.rs/national.rs, runtime calls.rs, interp lib.rs
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part C). Reads of precision/is_limited outside arithmetic (see T0040 review) get their own rule or UB point.

## Time

## Log

- 2026-12-29 pm: dropped: joined to T0375, the same cause.

- 2026-12-24 pm: split from T0360.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
