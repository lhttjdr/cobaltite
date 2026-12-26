---
id: T0663
title: Micro Focus - run-time routines ignore RETURNING/GIVING of their CALL silently
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
depends: [T0661]
started: 2026-12-26 17:31
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0663-routines-returning
updated: 2026-12-26 17:31
---

## Brief

Read, not measured (review of T0661): in run the routines for unit tests, DL/I, Oracle (SQLLIB), OpenTP1 and the MQI ignore RETURNING of the CALL, numbers too (Machine::call, interp lib.rs about 1025): the item keeps its old value, silently. Trace native and Java. Find per routine family what its manual returns (a value by RETURNING, or RETURN-CODE only); set the item, or refuse before the call. Tests per family; docs en/zh/ja.

## Time

- 2026-12-26 17:31 → (open) runtime-engineer

## Log

- 2026-12-26 11:46 pm: created from the review of T0661.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
