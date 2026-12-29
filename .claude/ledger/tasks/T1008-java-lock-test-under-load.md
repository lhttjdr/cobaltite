---
id: T1008
title: Java - the test lock_mode_and_sharing_…_ufi025 failed once under load
short: Java 锁测试偶发失败
state: running
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-java tests of locks]
progress: 0
batch: 298
---

## Brief

Failed once on a machine at load over 200, then passed 4 times (T0884). Find whether the test waits by time or the runtime has a race; a real race is corrected, a wait by time replaced.

## Log

- 2026-12-29 pm: moved up, now: every agent and every full test pays for a test that fails at times.

## Time

## Result

## Notes for others
