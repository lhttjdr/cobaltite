---
id: T0371
title: "Java translation of programs run with --debugging (End::Debug inside statements)"
owner: java-engineer
priority: medium
size: L
estimate_h: 6.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0371-java-debugging
branch: t0371-java-debugging
depends: T0029
claims: crates/cobaltite-java (statements, debugging)
kind: code
phases: [study, design, code, unit]
---

## Brief

Split from T0029 (see tasks/T0029-java-statements.md Result and Log 07:16 for what was found). The IR puts End::Debug inside statements while translation goes statement by statement; find a place for it so USE FOR DEBUGGING / --debugging runs equal to the interpreter, or refuse precisely.

## Time

## Log

- 2026-12-24 pm: split from T0029.

## Result

## Notes for others
