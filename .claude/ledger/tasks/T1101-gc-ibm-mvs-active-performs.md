---
id: T1101
title: GnuCOBOL - GC+IBM and GC+MVS come back at the end of any active PERFORM range, as cobc -std=ibm and -std=mvs do
short: GC+IBM 的活动 PERFORM
state: running
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: [T0935]
claims: []
progress: 0
batch: 295
---

## Brief

Measured with cobc 3.2 (T0935). In Java a PERFORM is a method call and cannot come back past another one. The docs say not yet.

T0935 (5f945fb3b) gives GC+IBM and GC+MVS the value of GC. Left for this task: 188, 194 and a PERFORM left inside an INPUT PROCEDURE (CTL-207, CTL-217; cobc -std=ibm and mvs: `p1 p2 out sorted back`).

## Log

## Time

## Result

## Notes for others
