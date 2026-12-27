---
id: T0829
title: Java on Windows - CLOSE gives status 30 when several runs start at once on one relative file
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 28
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: []
claims: [closing and replacing of files in the Java runtime, two_runs.rs]
commits: [0ec038405]
---

## Brief

GitHub Actions run 52040938324 of main 56246a6e8 (Windows): `many_runs_at_once_lose_nothing_bkfhfhshafs002`, two_runs.rs:970, Java: "00 30" instead of "00 00", so WRITE worked and CLOSE did not: the record may be lost. Find the cause (likely: the finished file is put in place while another process has it open to look at it, which Windows refuses). Correct it in the Java runtime; look whether the Rust runtime can meet the same (one_path.rs, run_lock) and whether any status 30 leaves the old file whole. No longer waiting to hide it: a wait is right only where Windows itself gives a passing error, bounded and with a reason.
two_runs took 1,937 s of the 70 minutes of that run: shorten it without losing a case (processes in parallel, fewer rounds on CI, or one way per case where the ways do not matter).

## Time

- 2026-12-27 13:02 → 13:08 runtime-engineer (code first)
- 2026-12-27 13:10 → 13:13 runtime-engineer (after the review, code first)

- 2026-12-27 13:20 → 13:39 runtime-engineer (tests on EC2 and here)

## Log

- 2026-12-27 13:01 pm: created from the red run of GitHub Actions.

- 2026-12-27 13:08 runtime-engineer: code, tests and docs written, not compiled, not committed; patch C:/Users/lhttjdr/.cobaltite/patches/T0829.patch on 91fe02e7a. Needs EC2.
  Runs, Linux: check --locked --workspace --tests; test -p cobaltite-runtime --lib; -p cobaltite-description --lib; -p cobaltite-cli --test two_runs and --test opentp1; -p cobaltite-java (the runtime changed); -p cobaltite-rules --test manual_pages.
  Runs, Windows (win.sh, .exe run here): -p cobaltite-runtime --lib run_lock; -p cobaltite-cli --test two_runs (needs cobaltite.exe), first close_while_something_has_the_file_open and many_runs_at_once several times, then all of it with its time.

- 2026-12-27 13:15 runtime-engineer: the five points of the review are in T0829.patch (91fe02e7a), not compiled. Needs EC2.
  Runs added: -p cobaltite-mcs; -p cobaltite-cli --test mcs. Cargo.lock was edited by hand (cobaltite-mcs needs cobaltite-runtime): --locked shows whether it is right.
  A try after the limit is always made, in Rust and Java. The Windows test of two_runs is done again when the machine was too slow; the unit tests have a limit of 600 s.
  Order, as GitHub waits for Windows: first of all, with T0830 on top, win.sh r284-locks build '-p cobaltite-cli --test two_runs' and '-p cobaltite-runtime --lib' (with the program cobaltite); get and run them here while the Linux runs go on there.

- 2026-12-27 13:39 runtime-engineer: committed 0ec038405. This tree alone, Linux: workspace check 0 warnings; two_runs 31/31 (58 s); runtime, mcs, description, manual_pages green.
  Windows 11 here, with T0830 on top: run_lock 9/9; two_runs 27/27 in 570 s with 1 test thread and 3 jobs; close_while_something_has_the_file_open; many_runs_at_once 4 times (3 times with 10 rounds), all green. The time on GitHub is not known yet (it was 1,937 s).
  In a folder where win.sh built, manual_pages fails (cited_pages_are_tested): the link crates/cobaltite-interp/tests/sql/C: makes the test read the whole tree twice. Not a defect of the code; a clean folder is green.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

- Cause: each OPEN looks at the data file (attributes, real path) before it has the lock. Java replaces the file at CLOSE with MoveFileEx, which Windows refuses (access denied) while anyone has the old file open. Shown here with the same call from node; the red test itself was not repeated.
- Java: CLOSE tries the replacing again for up to 5 s, on Windows only, and not for a read-only file. After that 30.
- Rust: std::fs::rename replaces a file which others have open with FILE_SHARE_DELETE (source of std read), so runs do not hinder each other; one open without it, as by a scanner, does. The same bounded wait: run_lock::replace, used by keyed.rs and for the TAM tables of OpenTP1.
- Status 30 from a failed replacing leaves the old file whole and no .new. Only writing in place (folder closed to the run) can leave parts of both if broken off, as the docs tell already.
- two_runs: each different program is made once for all tests, the Java runtime is compiled once per set of classes, java and javac run with the fast compiler only, tests which went one way after the other run in parallel. No case is gone. many_runs_at_once has 3 rounds instead of 10 where there are fewer than 8 jobs. New time not measured.


### Review

2026-12-27 13:10 cobol-reviewer, T0829.patch on 91fe02e7a, by reading only, nothing compiled: **PASS** for the code, with one addition to the docs before the commit (3).

1. The wait is right, and changing the looking could not replace it. The lock is found by the real path of the data, so each OPEN has to look at the file (link, real path) before it can have the lock; and a scanner or another program can have the file open whatever our runs do. The wait is bounded, only on Windows, only for access denied and sharing violation, not for a read-only file. A run which is refused at OPEN waits up to about 0.2 s for the lock before it looks again, so 5 s with a try each 10 ms is ample.
2. No record is lost while it waits, and the lock is held. Java: `closing()` calls `freeForRuns()` after `save()`. Rust: the lock belongs to `open`, which is dropped after `save`. The new file is written in full before the first try; each try either replaces the file or leaves both. A run killed while it waits leaves the old file and a `.new`.
3. After 5 s: the file is as it was, but the loss is not told clearly.
   - Docs (execution.md, en, zh, ja): "the file stays as it was" does not say that everything which the run wrote since OPEN is lost, although each WRITE had 00. Add that, and that a program has to look at the status of CLOSE.
   - At run time a program with FILE STATUS which does not look after CLOSE gets no word, in all three ways. That is older than this patch and holds for every failed CLOSE. A warning on standard error with the file and the reason, as for a file without a lock, would do it. Worth a task, medium or higher, as the records are lost silently.
4. two_runs: no case is gone. What is shared is only read (source, executable, classes); each case has its own data folder and runs in it. The key has way, dialect, levels and source. What was made is removed only when no test has a folder, under the lock which a new test needs too. After a failed test it stays. Fewer rounds with less than 8 jobs (3 of 10) is less chance to find a race, not a lost case; GitHub runners always have 3.
   - Small: the runtime of Java is shared by the names of its classes, not by their text. Today they are constant texts, but the class of the switches is generated under one name. Put the texts into the key, or a program with switches gets those of another.
   - Small: with `--test-threads=1` all is made again for each test, as no test has a folder in between.
5. Tests on a loaded machine: they hold, except for one which could fail. In `close_while_something_has_the_file_open`, and in `replaced_when_it_is_closed` of run_lock.rs, the test has to close the file within 5 s after the first try. A test thread which does not run for that long gives a false 30; unlikely (0.1 and 0.2 s are planned), but possible on a runner which compiles for other tests at the same time. The case which stays open does not depend on time, and `read_only_is_not_waited_for` and `replaced_or_as_it_was` have 5 s for one call.

Small: Java gives up at once when `canWrite()` cannot read the attributes (it is false then), Rust waits. Ask in Java for a file which is there and cannot be written.

Not run: any test. Not repeated: the refusal of MoveFileEx. Not checked: the times.

### Second look

2026-12-27 cobol-reviewer, T0829.patch with the points of the review, by reading only, nothing compiled: **PASS**. All five are closed.

- Docs (en, zh, ja) tell that everything since OPEN is lost and that the status of CLOSE has to be looked at. Small: a full disk gives 34 in run and compile, so "the status 30" is not the only one.
- The runtime of Java is shared by the names and texts of its classes.
- `replace` in Java: read only is a file which is there and cannot be written, as in Rust.
- Load: the last try is always after the limit, in both. The Windows test counts a round only if the file was closed within 5 s of a time before CLOSE began, so a slow machine repeats it and gives no false 30; at most 20 rounds. The unit tests have 600 s.
- Journal of cobaltite-mcs: `run_lock::replace`, with the lock of the journal held and its own handle closed before. No cycle: cobaltite-runtime needs only cobaltite-rules, and cobaltite-core for its tests. The entry in Cargo.lock is in the right place and order.

Not run: any test, `--locked` neither.

### Commit

2026-12-27 cobol-reviewer: **PASS**. 0ec038405 is the patch of the second look, without a difference. Status 34 is in the docs with 20c9addd5 (T0830).

## Notes for others

- None.
