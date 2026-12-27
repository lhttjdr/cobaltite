---
id: T0835
title: test --java - files left open are not closed after a run-time error in a case, and a file which cannot be saved after STOP RUN gives a wrong message
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 8
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: [CobolUnit.java]
commits: [6a3ff9018]
---

## Brief

From the review of T0831 (by reading), `CobolUnit.run`:
1. After a run-time error in a case the files left open are not closed: changes to relative and indexed files are lost, while the interpreter and the Java main save them.
2. A case that ends with STOP RUN and leaves a file open which cannot be saved: "the test suite ended ... before it told what came of its calls" with a stack trace instead of "F could not be written" (`end.run()` is called inside the catch of StopRun).
Cross-check tests with `cobaltite test`, text and JSON.

## Time

- 2026-12-27 13:59 → 14:00 runtime-engineer (code first)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 5 min counted here)

## Log

- 2026-12-27 13:52 pm: created.

- 2026-12-27 14:00 runtime-engineer: code, tests and docs written, nothing compiled or run. Needs EC2. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0835.patch, on top of T0834.patch (its tests use the warning of T0834); the changes are uncommitted in the worktree.
  Runs: `check --locked --workspace --tests`; `-p cobaltite-cli --test unit_test --test json --test two_runs`; `-p cobaltite-native -p cobaltite-java`; `-p cobaltite-rules --test manual_pages`. The test of files which cannot be written is for Linux only (/dev/full).
- 2026-12-27 15:07: needs EC2: on tree 7faa4be7 (all of T0834 to T0837) the rest of the runs, `cargo test --locked -p cobaltite-java` from `mf_record_locks` on, `-p cobaltite-llvm`, `-p cobaltite-native`. Green on it: check of the workspace, cobaltite-runtime, -rules, -semantics, -ir, -interp, cobaltite-cli two_runs 38, unit_test 12, compile 29, json 24, manual_pages 3, cobaltite-java before `mf_record_locks`. The box is stopped since about 15:01. Nothing committed. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0835.patch (HEAD to tree d60c8f88), commit it first. That tree alone was not built; its parts were, inside 7faa4be7.
- 2026-12-27 15:17: unchanged. Series of patches in C:/Users/lhttjdr/.cobaltite/patches/, each on the one before, base 1f20366b7 (checked with git apply; it replaces the older files):
  1. T0835.patch → tree d60c8f88
  2. T0834-T0836-T0837.patch → tree 2b51e160 (without T0835)
  3. T0843.patch → tree 8ae5802e
  4. T0674.patch → tree 3a4ec319, which is the worktree
- 2026-12-27 15:34: patches 2 to 4 saved again after the second review of T0837 (same names, base 1f20366b7, checked with git apply): T0835.patch → tree d60c8f88, T0834-T0836-T0837.patch → dca3805f, T0843.patch → e988cc60, T0674.patch → b1b1b452, which is the worktree. The trees named above are replaced.
- 2026-12-27 15:39: patches 2 to 4 saved again (same names, checked with git apply): T0835.patch → d60c8f88, T0834-T0836-T0837.patch → 7a981556, T0843.patch → 2f6e52af, T0674.patch → d5214cee = worktree. They replace the trees above.
- 2026-12-27 15:40: patches 2 to 4 saved again (same names, checked with git apply): T0835.patch → d60c8f88, T0834-T0836-T0837.patch → 5aa6fd6b, T0843.patch → ea975c2f, T0674.patch → bd2a163c = worktree. They replace the trees above.
- 2026-12-27 17:04: committed, series 6a3ff9018 (T0835), 684034918 (T0834, T0836, T0837), 81512296d (T0843), 13cdbc26f (T0674) on r284-locks. The first three were checked by themselves too (check of the workspace, runtime, two_runs, unit_test). Tip 13cdbc26f, Linux: check of the workspace without warnings, runtime 202, rules 254 (manual_pages 3), interp 1625, java 894, llvm and native 2, cli two_runs 47, unit_test + compile + json 66, all passed. Windows: two_runs 36 passed, run and Java only (no clang there).
- The test `files_left_open_which_cannot_be_written_guid_e3d17bf8` is in 684034918, as it needs the warning of T0834. The title of 6a3ff9018 has no blank line after it; not rewritten, as batch288 has it.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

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
