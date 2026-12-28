---
id: T0983
title: CICS: HANDLE ABEND RESET after CANCEL reactivates the exit
short: CICS：HANDLE ABEND RESET
state: planned
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-description/src/cics/exec/control.rs, crates/cobaltite-java (CICS)]
progress: 0
batch: 294
---

## Brief

Read, not run: after HANDLE ABEND CANCEL, RESET should reactivate the exit (SC34-7402-00, p. 315), but control.rs forgets it at CANCEL. Confirm with a program, correct in run, compiled and Java, rows and tests.

## Log

## Time

## Result

## Notes for others
