---
id: T0477
title: "MF check: INVOKED in an ordinary program, an IS PROTOTYPE prototype, or a method of a non-external class"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0477-invoked-elsewhere
branch: t0477-invoked-elsewhere
depends: T0476
claims: crates/cobaltite-semantics (INVOKED checks), its tests, docs OO MF page
---

## Brief

From T0476 (tasks/T0476-invoked-as-point.md, Open): check still accepts INVOKED outside an external class's method interface (ordinary program, IS PROTOTYPE prototype, method of a non-external class). HRLHLHOOXT08 allows it only in a method interface nested in an external class. Decide per manual (error vs registered point), test at the place, Java/run alike, docs en/zh/ja.

## Time

## Log

- 2026-12-25 09:51 pm: created from T0476's notes.

## Result

## Notes for others
- 2026-12-25 09:57 pm: from T0476 review: run executes an ordinary MF program with INVOKED in its header (missing refusal) - priority within this task. Source: tasks/T0476-invoked-as-point.md
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
