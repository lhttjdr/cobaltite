---
id: T1092
title: Windows: warnings on locks show paths with the prefix \\?\
short: Windows：锁警告里的路径前缀
state: todo
priority: low
size: S
estimate_h: 0.5
owner: runtime-engineer
worktree:
branch:
depends: [T1037]
claims: [crates/cobaltite-runtime/src/files.rs]
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

Seen in the Windows log of batch 293: data.cobaltite-records and data.cobaltite-lock are shown with \\?\. Show the path as the user wrote it; correct the comment in user_rules.rs:85; translate_file of cobaltite-kg reads mixed line ends the old way.

## Log

## Time

## Result

## Notes for others
