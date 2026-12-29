---
id: T1094
title: The test folders_of_ended_runs_are_removed fails now and then
short: 偶发失败的测试（文件锁）
state: running
priority: high
size: S
estimate_h: 0.5
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [apps/cobaltite-cli/tests/three_ways.rs]
progress: 0
batch: 295
---

## Brief

Seen once on 2026-12-29 (T1027), then 6 of 6 green. Probably a process started by another test still holds the file lock (inherited descriptor). Prove it, correct the test or the lock (close on exec).

## Log

- 2026-12-29 pm: moved up, now: every agent and every full test pays for a test that fails at times.

## Time

- 2026-12-29 13:00 → (open) manual-researcher

## Result

## Notes for others
