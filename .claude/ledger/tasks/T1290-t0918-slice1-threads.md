---
id: T1290
title: T0918 slice 1: threads (THREAD-LOCAL-STORAGE, pointers, START/WAIT)
short: 线程审计第 1 片：线程本地存储与指针
state: planned
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1290
branch: t1290
depends: [T0918]
claims: []
progress: 0
batch: 306
---

## Brief

First slice of T0918 (defects-only audit, threads): THR 001-040; study studies/T0918.md slices and selfcheck/T0918-points.md P1-P12: pointer sizes via ED 7.0 en pages and evidence record, THREAD-POINTER 4/8 with P64, THREAD-LOCAL-STORAGE as working storage in three ways, START/WAIT/OPEN lowering places (START T goes to files.rs:2104 IR bug), SET rows, CBL_* library rows, check/lint/graph cells, docs told; T1125 first.

## Log

## Time

## Result

## Notes for others
