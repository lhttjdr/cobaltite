---
id: T0475
title: "PL/SQL interpreter: q'...' quoted literals (now not_yet at plsql parser.rs:1663)"
owner: procobol-engineer
priority: low
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: dropped
worktree:
branch:
depends:
claims:
updated: 2026-12-30 04:24
---

## Brief

From docs/todo.md (plsql parser.rs:1663), found untagged by the T0448/T0451/T0449 review (2026-12-25). PL/SQL interpreter: q'...' quoted literals (now not_yet at plsql parser.rs:1663). Research first where the manual is unclear; tests naming the page; docs en/zh/ja.

## Time

## Log

- 2026-12-25 08:30 pm: created (every open todo item gets a task).

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0008 (backlog check): crates/cobaltite-plsql/src/parser.rs:1721; tests/cases/blocks.toml:55 pins the refusal
