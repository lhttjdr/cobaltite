---
id: T1034
title: Java: DISPLAY of a numeric EXTERNAL item without a value stops (IBM)
short: Java：无初值 EXTERNAL 数值项 DISPLAY 停止
state: planned
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: [T0953]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Found by T0953 (its task file, Open): Java stops where run goes on. Page first (EXTERNAL without VALUE), rows, then the same in run, compiled and Java.

## Log

## Time

## Result

## Notes for others

### Added (PM, 2026-12-29)

Also `policy_of_file.rs::omitted_parameter_passed_on_uca001#ddfd8042`: a section of the DECLARATIVES gives Java that warns of "this" (an error with -Werror only).
