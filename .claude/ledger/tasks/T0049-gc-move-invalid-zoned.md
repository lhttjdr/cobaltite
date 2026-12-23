---
id: T0049
title: "GnuCOBOL: MOVE of non-digit DISPLAY numbers as cobc does"
owner: runtime-engineer
state: running
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
started: 2026-12-23 13:48
finished:
worktree: ../koopa-rs-t0049-gc-move-nondigit
branch: t0049-gc-move-nondigit
depends: []
claims:
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-runtime/**
  - crates/cobaltite-java/**
evidence: []
commits: []
updated: 2026-12-23
---

## Brief

todo.md "Execute more of COBOL": cobc 3.2 copies the characters by the point, space → zero ('12A' → 012A / 2A; ' 1 ' → 0010; trailing sign kept or 0; separate sign '-' only for '-'), measured with all -std values. Needs a rule of its own, in the interpreter and in Java (cross-check). Measure with cobc only, never read libcob.

## Time

- 2026-12-23 13:48 → (open) runtime-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-23 13:48 runtime-engineer: started; measuring with cobc 3.2

## Result

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
