---
id: T1012
title: IBM: a table element with OCCURS DEPENDING ON whose object is in the same element crashes
short: IBM ODO crash in a table element
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-semantics]
progress: 0
batch: 295
---

## Brief

cobaltite run --dialect IBM ends with a stack overflow for a table element that holds C OCCURS 1 TO 3 DEPENDING ON N with N in the same element. Program: /tmp/claude-1000/s/124976812947/scratchpad/t0884r/odo2.cbl (copy in ~/.cobaltite/patches/batch294/t1012). Seen on main before T0884 only. Find what the Language Reference says about the object inside the element, then run it or refuse it with the page; never crash. Try run, compile, java, check and graph.

## Log

- 2026-12-29 pm: moved up, now: a crash (class A).

## Time

## Result

## Notes for others
