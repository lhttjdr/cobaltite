---
id: T1094
title: The test folders_of_ended_runs_are_removed fails now and then
short: 偶发失败的测试（文件锁）
state: review
priority: high
size: S
estimate_h: 0.5
owner: runtime-engineer
worktree: ../koopa-rs-t1094-flaky
branch: t1094-flaky
depends: []
claims: [apps/cobaltite-cli/tests/three_ways.rs]
progress: 95
batch: 295
---

## Brief

Seen once on 2026-12-29 (T1027), then 6 of 6 green. Probably a process started by another test still holds the file lock (inherited descriptor). Prove it, correct the test or the lock (close on exec).

## Log

- 2026-12-29 pm: moved up, now: every agent and every full test pays for a test that fails at times.

## Time

- 2026-12-29 13:00 → 2026-12-29 13:21 manual-researcher (with T1008)

## Result

Commit 986f272ba (branch t1094-flaky). Cause, by reading and by a test: `flock` belongs to the open file; Rust sets close on exec, but between fork and exec the process which a parallel test starts (`a_worker_has_one_processor`) still has the descriptor, so closing the file did not free the lock. Both locks are now given back by a call when they are dropped.

- `three_ways.rs::folders_of_ended_runs_are_removed`: holds a second descriptor of the ended run, so the case is tested each time.
- The same gap in `RunRecords` (cobaltite-runtime) where something is not given back one by one, as `fill` in `two_runs.rs::programs_which_differ_and_cannot_be_told` or after an error: corrected, `run_records.rs::free_while_a_process_which_starts_has_the_file`, design row in mf-run-locks.tsv.
- `RunLock`, the journal of cobaltite-mcs and the folder of analyze had the call already (82d520c9d, c0efadff9).
- Waits by time in the lock tests of two_runs.rs, mcs.rs and service.rs ("it did not wait"): a slow machine can only make them pass, not fail. Not changed.

Tests in the pool: both new tests fail without the calls; with them cobaltite-runtime --lib 227/227, two tests of three_ways.rs and two of two_runs.rs, each 20 times, 0 failures; cobaltite-java, run_records and mf_record_locks: 1/1 and 48/48. The whole of three_ways and precheck: not run.

## Notes for others
