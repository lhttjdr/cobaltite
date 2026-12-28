---
id: T0882
title: Java - the exit status of a called program and of STOP RUN is lost
short: Java 退出码
state: review
priority: high
owner: java-engineer
worktree: ../koopa-rs-t0882-java-exit-status
branch: t0882-java-exit-status
depends: []
claims: [cobaltite-java: main, StopRun, test harness; statements after CALL of a NULL pointer]
size: M
estimate_h: 2
actual_min: 72
progress: 100
updated: 2026-12-29 02:32
started: 2026-12-29 01:20
finished: 2026-12-29 02:32
commits: [65fcd34aa, 71cc72b95, 92a1541e1]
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

- 2026-12-29 01:20 → 02:32 java-engineer (72 min)

## Log

- 2026-12-29 01:20 java-engineer: started; read the defects, the main of the translator and the harness.
- 2026-12-29 01:30 java-engineer: case table: calls-301 to 335 (exit status; over 255 and open files as the PM asked) and calls-341 to 345 (defect 17), one block at the end of calls.tsv and call_cases.txt; ids from 301 so that T0885 can add 233 and up.
- 2026-12-29 01:30 java-engineer: harness: the code of the run comes after what is displayed (`with_code`), so all comparisons of tests/common compare it; sql.rs and markup.rs did so already. First run with it: no other program of the tests differs; `cobdata_subpaths` used the exit of the JVM, corrected in `java_run_with`.
- 2026-12-29 01:30 java-engineer: code and docs written, second run under way (progress by steps: cases, code, docs done; tests, precheck, commits left).
- 2026-12-29 02:15 java-engineer: committed 65fcd34aa (defect 1), 71cc72b95 (defect 17), merge of main 92a1541e1. Before the commits: cobaltite-java all green but for two errors of my new tests, corrected and run again; call_cases green with all new rows in run, compiled and Java; unit_test 15/15. The first precheck stopped in its tests as the disk of the machine was full (os error 28), started again.
- 2026-12-29 02:32 java-engineer: precheck of 92a1541e1 against 99f474689 ok (837 s): rules 31, call_cases and compile 35, interp sql 331, java lib/files_and_calls/micro_focus/objects 248, 0 failed. Not run: NIST Java, golden (batch); the other test files of cobaltite-java after the merge of main (green before it).

## Result

Done: `Cobol.StopRun` has the RETURN-CODE of the program which ends the run, `main` gives it to `Cobol.ends`; GIVING of GOBACK or EXIT PROGRAM reaches the caller's RETURN-CODE also where no program names it; the harness compares the status everywhere. A CALL by an item or NULL pointer which cannot come back has nothing after it.

Refused now, translated before: a CALL without GIVING of a program with GOBACK/EXIT PROGRAM GIVING of an item which is not an integer (such as X(4)), where no program names RETURN-CODE. It ended with 0 instead of what run gives; with a mention of RETURN-CODE it was refused already. Test `given_back_without_giving_of_the_call_hrlhlhpdf804`. Remedy: GIVING an item on the CALL.

The tree of commit 65fcd34aa alone (without the second) was not run by itself; the two together were.

## Notes for others

- T0883: after `run()` of the called object `call_one` (calls.rs) writes first the system area or `returnCode = s.returnCode` (1328), then `take_back` for each argument (1332). So GIVING X with X among the arguments (defect 5) and RETURN-CODE as an argument (defect 7) are overwritten by the copy: with shared storage no copy is made (`shared_storage`), else the order has to change. `take_back` (1669) computes the subscripts again (defect 4). The harness now shows a wrong status of these programs too.
- Open, not of this task: a method with RETURNING whose item it never uses gives Java which does not compile (`return this.;`).
- Test helper: `model_with` of interp/tests/sql/cases.rs drops the tree, so a WHENEVER in the second of two programs side by side in one source has no effect in the tests. The cobaltite command is right (checked with run and java). Two sources are used in the new test.
