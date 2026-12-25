---
id: T0563
title: "Java with parameters not known: screen, message, command-line, XML/JSON statements unchecked"
owner: java-engineer
priority: medium
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0556
claims: crates/cobaltite-java/src/unknown.rs, cobaltite-ir unknown::places for those statements
---

## Brief

From T0556 (tasks/T0556-open-after-unknown-mark.md, Open): unknown::places gives no places for screen (ACCEPT/DISPLAY screen), message, command-line/environment and XML/JSON statements. The interpreter refuses them while anything is not known; Java with parameters not known does not check them, so Java can run past a not-known value where run stops. Give these statements their real places (as T0556 did for file statements) so run and Java decide the same, or make Java refuse them as run does. Cross-check tests run and Java.
Done: tests, docs en/zh/ja if a documented limit changes, 0 warnings, committed green (git show --stat).

## Time

## Log

- 2026-12-25 pm: created from T0556 report.

## Result

## Notes for others
