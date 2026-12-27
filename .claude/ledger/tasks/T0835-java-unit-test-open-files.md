---
id: T0835
title: test --java - files left open are not closed after a run-time error in a case, and a file which cannot be saved after STOP RUN gives a wrong message
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 3
progress: 70
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: [CobolUnit.java]
commits: []
---

## Brief

From the review of T0831 (by reading), `CobolUnit.run`:
1. After a run-time error in a case the files left open are not closed: changes to relative and indexed files are lost, while the interpreter and the Java main save them.
2. A case that ends with STOP RUN and leaves a file open which cannot be saved: "the test suite ended ... before it told what came of its calls" with a stack trace instead of "F could not be written" (`end.run()` is called inside the catch of StopRun).
Cross-check tests with `cobaltite test`, text and JSON.

## Time

- 2026-12-27 13:59 → 14:00 runtime-engineer (code first)

## Log

- 2026-12-27 13:52 pm: created.

- 2026-12-27 14:00 runtime-engineer: code, tests and docs written, nothing compiled or run. Needs EC2. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0835.patch, on top of T0834.patch (its tests use the warning of T0834); the changes are uncommitted in the worktree.
  Runs: `check --locked --workspace --tests`; `-p cobaltite-cli --test unit_test --test json --test two_runs`; `-p cobaltite-native -p cobaltite-java`; `-p cobaltite-rules --test manual_pages`. The test of files which cannot be written is for Linux only (/dev/full).

## Result

- Java: the files left open are closed after a run-time error in a test case, as after other errors in the generated main; the first error is the one told.
- A file which cannot be written: "F could not be written" at the normal end and at CANCEL, without a place.
- STOP RUN: the runner refuses it in all three ways ("STOP RUN in ENTRY ...", exit 42) before it looks at a failure, so the message about the file cannot appear there, other than the brief expects. Java now tells `stopped` first and gives that refusal, not "the test suite ended".
- Found beside it and corrected: `test --compiled` had "the test suite ended" too, when CANCEL could not write a file (programs.rs of cobaltite-native).

### Review

2026-12-27 cobol-reviewer, T0835.patch on T0834.patch, by reading only, nothing compiled: **PASS** once it compiles and the tests pass. Both points of the brief are closed.

- After a run-time error, also an Error of the JVM, `end` closes the files. The first error is told before that, and a failure to close cannot replace it.
- Normal end and CANCEL: "F could not be written" without a place. `end` runs a second time then, which does nothing, as each file leaves the list of open ones when it is closed.
- STOP RUN: right that the brief expected something else. `judge` looks at `stopped` before a failure, and all three ways tell `stopped` before they close, so each refuses with 42.
- `test --compiled` at CANCEL: the runner is told, and outside a test the message is on standard error as before.
- Tests: end, CANCEL, error and STOP RUN, text and JSON, the three ways compared with each other; the records kept after an error also on Windows. Docs in en, zh and ja agree with them.

Seen beside it, older, small: in compile, output that cannot be written (DISPLAY, STOP literal, "display" of the class library, screens) still ends with a message on standard error only, so `test --compiled` says "the test suite ended" there (lib.rs `cbl_display_end` and `cbl_pause`, objects.rs `write_out`, screens.rs `screen_ends`).

## Notes for others
- 2026-12-27 13:55 reviewer (reading 1f20366b7), both confirmed:
  - CobolUnit.java:79, :81: the catches only call `failed(...)`; another Error is not caught. The generated main catches `RuntimeException | Error` and calls `CobolFile.closeAllAfterError()` (procedures.rs:990). :74: `end.run()` in the StopRun catch can throw `Cobol.NotClosed` (unit_test.rs:677 then says "the test suite ended").
  - `failed` puts `Cobol.where(e)` before the message; not for NotClosed (as Cobol.java:139), also at the normal end. There `calls` is already one past the last call: see how unit_test.rs reads it.
  - `end` does nothing when no program uses files (unit.rs:100). A failure to close must not replace the first error.
  - Tests: unit_test.rs with the setup of `not_closed` in two_runs.rs; with and without --java, text and JSON; run-time error, STOP RUN, normal end.
