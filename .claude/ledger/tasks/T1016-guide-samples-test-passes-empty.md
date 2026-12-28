---
id: T1016
title: The test samples_of_the_guide passes without testing anything when its folder is not set
short: 指南示例测试空跑也算通过
state: running
priority: high
size: S
estimate_h: 1
owner: procobol-engineer
worktree: ../koopa-rs-t1016-guide-samples
branch: t1016-guide-samples
depends: [T0933]
claims: [apps/cobaltite-cli/tests/oracle.rs, tools/dev/pool-run.sh]
progress: 0
batch: 294
---

## Brief

samples_of_the_guide passes when COBALTITE_PROCOBOL_GUIDE is not set; pool-lane.sh sets it, pool-run.sh does not. It hid ORA-24333. Set it in pool-run.sh too, print Skipped as other tests do, and let the full merge test fail on a skip. Look for other tests which return early in silence when a variable or folder is missing.

## Log

## Time

- 2026-12-29 08:12 → (open) procobol-engineer

## Result

## Notes for others
