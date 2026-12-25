---
id: T0479
title: "Java: an ASSIGN file the description does not place is opened by name (run/compiled refuse); Java refuses a description with [files]"
owner: java-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0479-java-assign-unplaced
branch: t0479-java-assign-unplaced
depends:
claims: crates/cobaltite-java (file open, description [files]), its tests
---

## Brief

Found by T0447 (tasks/T0447-cobsql-cstop.md, Notes for others): run and compiled refuse an ASSIGN file that the description does not place; Java opens it by its name instead, and refuses a description that has [files]. Java must do what run does or refuse before running: make Java refuse the unplaced file as run does (same message), and implement or refuse-before-running the [files] case consistently. Cross-check tests; docs en/zh/ja (translation/java.md).

## Time

## Log

- 2026-12-25 10:16 pm: created from T0447's notes.

## Result

## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
