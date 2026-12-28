---
id: T0882
title: Java - the exit status of a called program and of STOP RUN is lost
short: Java 退出码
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
progress: 70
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
- 2026-12-29 01:30 java-engineer: case table: calls-301 to 335 (exit status; over 255 and open files as the PM asked) and calls-341 to 345 (defect 17), one block at the end of calls.tsv and call_cases.txt; ids from 301 so that T0885 can add 233 and up.
- 2026-12-29 01:30 java-engineer: harness: the code of the run comes after what is displayed (`with_code`), so all comparisons of tests/common compare it; sql.rs and markup.rs did so already. First run with it: no other program of the tests differs; `cobdata_subpaths` used the exit of the JVM, corrected in `java_run_with`.
- 2026-12-29 01:30 java-engineer: code and docs written, second run under way (progress by steps: cases, code, docs done; tests, precheck, commits left).

## Result
