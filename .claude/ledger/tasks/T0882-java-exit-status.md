---
id: T0882
title: Java - the exit status of a called program and of STOP RUN is lost
state: running
priority: high
owner: java-engineer
worktree: ../koopa-rs-t0882-java-exit-status
branch: t0882-java-exit-status
depends: []
claims: [cobaltite-java: main, StopRun, test harness; statements after CALL of a NULL pointer]
size: M
estimate_h: 2
actual_min: 0
progress: 5
updated: 2026-12-29 01:20
started: 2026-12-29 01:20
---

## Brief

Defects 1 and 17 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- The harness of the cobaltite-java tests never compares the exit status with that of run: make it compare first, everywhere, and correct what that shows (list it in the log; a large other cause becomes a task of its own).
- T0866 (running) changes GOBACK/EXIT PROGRAM/STOP RUN GIVING in statements.rs of cobaltite-java: stay out of those lines.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time

- 2026-12-29 01:20 → (open) java-engineer

## Log

- 2026-12-29 01:20 java-engineer: started; read the defects, the main of the translator and the harness.

## Result
