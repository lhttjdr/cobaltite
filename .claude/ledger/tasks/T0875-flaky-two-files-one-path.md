---
id: T0875
title: Test two_files_on_one_path_refused_ufi024 (Java) fails now and then
short: 偶尔失败的 Java 测试
state: running
worktree: ../koopa-rs-t0875-flaky-files
branch: t0875-flaky-files
priority: high
owner: runtime-engineer
depends: T0859, T0670
claims:
size: S
estimate_h: 2
actual_min: 0
progress: 70
updated: 2026-12-29
---

## Brief

Once in a full run of the Java micro_focus tests (T0858, 2026-12-29, shared pool machine) the files of run and Java differed; three whole runs and two single ones after it passed. The commits of T0858 do not touch files or locks (second review, 01:02).

Find out whether the test (a shared path, two programs at once) or the program (a lock or a write order in the Java runtime or in run) is at fault: the first is a correction of the test, the second a wrong result. Run it many times under load on a pool machine. No retry in the test.
After T0859 and T0670, which change the same files (`one_path`, `CobolFile.java`).

## Time

- 2026-12-29 02:21 → (open) runtime-engineer

## Added by the PM

A second one: `close_puts_changes_beside_a_file_into_it_...` (cobaltite-java, micro_focus) failed in 2 of 4 full runs on a loaded machine (T0865, 6c8323a8c); run left `there.cobaltite-writes`. It passes alone. T0844 is suspected, not proved: a file left behind may be a real race between two runs. Worktree from the merged tree of batch 291 (T0670 in, T0859 not yet: merge it when it passes).

## Log

- 2026-12-29 02:37 runtime-engineer: cause found. On Linux the lock of `run_lock.rs` belongs to the open file, and Drop gave it back only by closing. A process which another thread starts has that open file too until its program is there. With two files of one run which make the same mark (`.cobaltite-writes`), the first one's lock then outlives its CLOSE, the second is not the last, and the empty mark stays. Older than T0844 and batch 291: the marks came with 043b96487. The unit test `free_while_a_process_which_starts_has_the_file` shows it each time without the fix.
- 2026-12-29 02:37 runtime-engineer: before the fix java micro_focus failed in 1 of 6 runs (a third test, `external_files_shared_in_two_ways_...`, same file left). Fix: Drop gives the lock back itself. After it 12 of 12 runs with 130 passed, runtime --lib 211 passed, java run_records 1 passed. Not committed: two_runs, opentp1, mf_one_path and mf_record_locks were still running; precheck not run. Changed: `crates/cobaltite-runtime/src/run_lock.rs`, `design/cases/mf-run-locks.tsv`.
- 2026-12-29 02:37 runtime-engineer: seen by reading: `crates/cobaltite-mcs/src/journal.rs` also frees its lock only by closing the file.

Also here (PM): crates/cobaltite-mcs/src/journal.rs frees its lock only by closing the file; the same correction with a test.
- 2026-12-29 02:43 runtime-engineer: with the fix also two_runs and opentp1 (181 together), mf_one_path and mf_record_locks (68 together) passed, 0 failed. The same correction in crates/cobaltite-mcs/src/journal.rs with a test (RLK004): written, not built. run_records.rs gives its locks back by unlock already, except where `Member` cannot take the gate. Nothing committed. Next: tests, commit, precheck.

## Also seen (batch 291, 292)

Java tests that failed once on a loaded machine and passed again: `external_files_shared_in_two_ways…` (T0710), `close_puts_changes_beside_a_file_into_it_…` (T0866). See whether the cause of this task explains them.
