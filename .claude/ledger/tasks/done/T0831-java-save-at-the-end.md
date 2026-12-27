---
id: T0831
title: Java - exit code when a file left open cannot be saved at the end, and status 34 for a full disk at CLOSE, as run and compile
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0830]
claims: [CLOSE of keyed files in the runtimes]
commits: [1f20366b7]
---

## Brief

Found by reading in T0830. Java exits 0 where run and compile exit 3 when a file with FILE STATUS is left open and cannot be saved at the end of the run; a full disk at CLOSE gives 30 in Java, 34 in run and compile. Make Java equal, with cross-check tests; add tests of the warning of T0830 for CANCEL and SORT GIVING.

## Time

- 2026-12-27 13:15 → 13:18 runtime-engineer (code first)
- 2026-12-27 13:39 → 13:50 runtime-engineer (tests; partly beside T0829)

## Log

- 2026-12-27 13:15 pm: created from the report of T0830.

- 2026-12-27 13:50 runtime-engineer: committed 1f20366b7. Linux: workspace check 0 warnings; two_runs 34/34, json 24/24, unit_test 10/10, cobaltite-java 884/884, manual_pages 3/3, nist samples, coverage and compile 43/43 (the coverage in Java skips without JaCoCo). Not run on Windows: the new tests are for UNIX.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

- A file left open which cannot be saved, at the end of the run, CANCEL and EXIT PROGRAM with RM: exit code 3 and "F could not be written" in Java too, with or without FILE STATUS. Java closes the other files all the same. After another run-time error that one is told.
- A full disk: 34 in Java at CLOSE of all files, and at WRITE and REWRITE of sequential ones. Java has only the text of the system for it, so the English texts are known, and otherwise the free space is asked.
- Full disk in the tests: the name of the new file, with the number of the process, is a link to /dev/full (Linux only, never skipped there).
- Tests of the warning of T0830 at CANCEL, for INITIAL programs, SORT GIVING and files left open, in all three ways.

### Review

2026-12-27 cobol-reviewer, 1f20366b7, by reading only: **PASS**, the merge can go on. One small defect for a follow-up (3).

1. Status 34 by the free space: it can turn another error into 34 only where the disk really has no room.
   - It is asked only after a write failed, only if the text is not one of the English ones, and not for an error which names the file (no right, sharing violation, not there), which stays 30.
   - CLOSE of a relative or indexed file: 34 only if there is less room than the bytes not written yet. It is asked before the `.new` is deleted, so its room does not count as free. If all was written and only the replacing failed it stays 30, and so does "the record is too long", which comes before anything is written.
   - Sequential files: 34 only if there is no usable byte at all. What is left: another error of the device while the disk is full, or a file system which tells 0 for its room. The status is a failure either way and nothing is lost by it.
   - The other way round: where the new file cannot even be made as the disk is full, in a system not in English, it stays 30 (run and compile: 34).
   - Differs from Rust, small: a quota can give 34 in Java if the system counts it as free space, in Rust 30.
2. Exit code 3: right in the program itself. All files are closed, also after one fails; the first failure is told; after another run-time error that one is told. CANCEL and EXIT PROGRAM with RM throw it too, and no generated code between them and the main catches it. The message has no place, as in run and compile.
3. Defect, small: `test --java`, CobolUnit.java `run`. A test case which ends with STOP RUN calls `end.run()` inside `catch (Cobol.StopRun)`. If a file left open cannot be saved, NotClosed leaves `run` from there, as the catch beside it does not take it. The case is "errored", which is right, but with "the test suite ended (exit status: 1) before it told what came of its calls" and a stack trace, instead of "F could not be written". Before this commit it was so only for files without FILE STATUS. Also there: `failed` puts the place before the text of NotClosed (at CANCEL), other than `Cobol.failed`.
   No test has a file left open in `test --java`.

Seen beside it, older than this commit, not run: after a run-time error in a test case `CobolUnit.run` does not close the files left open, so changes to relative and indexed files are lost, where the interpreter and the generated main close them.

Tests: left open, CANCEL, SORT GIVING and CLOSE on a full disk, MF and GC, each way; sequential files on /dev/full. Not tested: the free space (as the notes tell), EXIT PROGRAM with RM, anything on Windows. Not run by me: any test.

## Notes for others

- From reading, not looked at in a run: a sequential file keeps some output in a buffer, so on a full disk WRITE can have 00 and CLOSE 34, and what was in the buffer is lost without the warning of T0830. The same in all three ways.
- The free-space way of telling a full disk, for systems not in English, has no test.
