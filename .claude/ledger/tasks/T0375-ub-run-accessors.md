---
id: T0375
title: "UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED"
owner: runtime-engineer
priority: medium
size: L
estimate_h: 8.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0375-ub-run-accessors
branch: t0375-ub-run-accessors
depends: T0360
claims: crates/cobaltite-rules/src/run.rs and its ~1,160 readers
kind: code
phases: [study, design, code, unit]
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part B). Option fields get accessor functions asking decide(); SELDOM_NEEDED goes.

## Time

## Log

- 2026-12-29 pm: takes over T0376 (brief: tasks/done/T0376-ub-arith-limits.md); its points are part of this task.

- 2026-12-24 pm: split from T0360.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
