---
id: T0461
title: "Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH"
owner: java-engineer
priority: medium
size: L
estimate_h: 3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: 
claims:
---

## Brief

From docs/todo.md (item group 12 in tasks/T0451-todo-cleanup.md Result). Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

## Result

## Notes for others
- 2026-12-25 pm note (from T0480): the Java test harness parses without a dialect (crates/cobaltite-java/tests/common/mod.rs:137); GC E(C+1) cross-check is listed not-yet there. Consider passing the dialect.
