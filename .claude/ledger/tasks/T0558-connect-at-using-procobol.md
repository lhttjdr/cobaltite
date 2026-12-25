---
id: T0558
title: "Pro*COBOL CONNECT ... AT db USING :s refused as OpenESQL syntax"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0552
claims: crates/cobaltite-ir/src/sql.rs (of_open_esql), Pro*COBOL CONNECT lowering
---

## Brief

Valid Pro*COBOL `CONNECT :u IDENTIFIED BY :p AT db USING :s` (Pro*COBOL Programmer's Guide G E-12, check the 19c page) is refused in Pro*COBOL mode as OpenESQL syntax by of_open_esql in cobaltite-ir sql.rs. Fix the classification so Pro*COBOL CONNECT ... AT ... USING lowers and runs (against Oracle, task slot), and keep OpenESQL CONNECT unchanged. Test at the default dialect with the manual page.

Done: tests naming the page, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed, never red.

## Time

## Log

- 2026-12-25 pm: created from T0552 "Notes for others" (tasks/T0552-closed-cursor-statements.md).

## Result

## Notes for others
