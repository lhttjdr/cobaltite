---
id: T0843
title: two_runs does not depend on the speed of the machine (GitHub's Windows runner stops the run which holds a file)
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0835]
claims: [apps/cobaltite-cli/tests/two_runs.rs, apps/cobaltite-cli/tests/limit/mod.rs]
commits: []
---

## Brief

GitHub run 52054468121 (22a6a37f7) failed in `sequential_file_of_a_run_which_was_first_hrlhlhpdf209_hrlhlhpdfa07`: BrokenPipe in `Holding::end`. Cause (its log): "The process … took longer than 600s and is stopped", 4 times. The helper `limit/mod.rs` stops the holding run, because the second programs are compiled while it holds the file. No product fault.
Wanted: build every program before a file is held, so that the limit covers only running; LIMIT keeps finding a run which hangs. Check the other tests which use `holding`. When a holding run was stopped, the test says so instead of BrokenPipe.
Done: two_runs green on Linux and on Windows (win.sh), time of the longest hold noted here.

## Time

- 2026-12-27 14:52 → … runtime-engineer (code first)

## Log

- 2026-12-27 14:52 pm: created; cause confirmed from the log of the GitHub run.
- 2026-12-27 14:54 Written, not compiled: every program is made before a run has the file open, and Program::by asserts it; a run stopped at the limit fails its test with that reason; each hold prints its time. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0843.patch (on tree 7faa4be7). Needs EC2: check -p cobaltite-cli --tests, test --test two_runs --test compile (-- --nocapture for the holds), win.sh two_runs.
