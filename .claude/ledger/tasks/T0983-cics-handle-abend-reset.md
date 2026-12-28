---
id: T0983
title: CICS: HANDLE ABEND RESET after CANCEL reactivates the exit
short: CICS：HANDLE ABEND RESET
state: blocked
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t0983-cics-abend-reset
branch: t0983-cics-abend-reset
depends: []
claims: [crates/cobaltite-description/src/cics/exec/control.rs, crates/cobaltite-java (CICS)]
progress: 70
started: 2026-12-29 06:23
updated: 2026-12-29 06:26
batch: 294
---

## Brief

Read, not run: after HANDLE ABEND CANCEL, RESET should reactivate the exit (SC34-7402-00, p. 315), but control.rs forgets it at CANCEL. Confirm with a program, correct in run, compiled and Java, rows and tests.

## Cases

design/cases/cics-handle-abend.tsv (CHA-001 to 015), design/cics-handle-abend.md, in the worktree.

## Log
- 2026-12-29 06:26 runtime-engineer: page confirmed (SC34-7402-00 p. 315, SC34-7401-00 p. 372); code (control.rs, used by run and compiled; Java refuses EXEC CICS), rows, tests and docs written, nothing compiled or run: no machine. Not committed: it is the index (staged) of the worktree, T0963 is what is not staged. progress by steps of the brief.

## Time
- 2026-12-29 06:23 → 2026-12-29 06:26 runtime-engineer (writing; tests to come)

## Result

## Notes for others

- CHA-014: an abend in a contained program whose surrounding program has an active exit is refused; the page gives it to that exit. Not part of this task.
- 2026-12-29 06:36 pm: blocked: written, not compiled; the pool has reached the money of 2026-12-29. Next: test and commit T0983 first, then T0963 (grammar: golden full too).
