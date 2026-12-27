---
id: T0843
title: two_runs does not depend on the speed of the machine (GitHub's Windows runner stops the run which holds a file)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 7
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0835]
claims: [apps/cobaltite-cli/tests/two_runs.rs, apps/cobaltite-cli/tests/limit/mod.rs]
commits: [81512296d]
---

## Brief

GitHub run 52054468121 (22a6a37f7) failed in `sequential_file_of_a_run_which_was_first_hrlhlhpdf209_hrlhlhpdfa07`: BrokenPipe in `Holding::end`. Cause (its log): "The process … took longer than 600s and is stopped", 4 times. The helper `limit/mod.rs` stops the holding run, because the second programs are compiled while it holds the file. No product fault.
Wanted: build every program before a file is held, so that the limit covers only running; LIMIT keeps finding a run which hangs. Check the other tests which use `holding`. When a holding run was stopped, the test says so instead of BrokenPipe.
Done: two_runs green on Linux and on Windows (win.sh), time of the longest hold noted here.

## Time

- 2026-12-27 14:52 → 14:54 runtime-engineer (code first)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 5 min counted here)

## Log

- 2026-12-27 14:52 pm: created; cause confirmed from the log of the GitHub run.
- 2026-12-27 14:54 Written, not compiled: every program is made before a run has the file open, and Program::by asserts it; a run stopped at the limit fails its test with that reason; each hold prints its time. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0843.patch (on tree 7faa4be7). Needs EC2: check -p cobaltite-cli --tests, test --test two_runs --test compile (-- --nocapture for the holds), win.sh two_runs.
- 2026-12-27 15:07: written, not compiled. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0843.patch (tree 7faa4be7 to 42d00438).
- needs EC2: `cargo check --locked --tests -p cobaltite-cli`; `cargo test --locked -p cobaltite-cli --test two_runs --test compile --no-fail-fast -- --nocapture`; two_runs with win.sh. Grep `Held for` for the longest hold and note it here.
- 2026-12-27 15:17: the same change on the new tree (2b51e160 to 8ae5802e); series in the log of T0835.
- 2026-12-27 15:34: the same change, now dca3805f to e988cc60.
- 2026-12-27 15:39: patch series saved again, trees in the log of T0835; nothing of this task changed.
- 2026-12-27 17:04: committed in 81512296d; tests in the log of T0835.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- two_runs makes every program before a file is held; making one while a file is held fails the test at once.
- LIMIT stays 600 s. A run that the limit stopped is told as "the run took longer than ..., so the test stopped it", not as BrokenPipe.
- Each hold prints its length (`Held for N ms`). Longest hold: Linux 7.7 s, Windows 9.8 s (36 tests in 980 s, one at a time). GitHub's runner itself: not run.

### Review

2026-12-27 cobol-reviewer, T0843.patch on tree 7faa4be7, by reading only, not compiled: **PASS** once it compiles and two_runs and compile are green.

- No #[test] and no fn line is touched. Of the asserts 14 lines go and 16 come: the same 14 moved, plus the check in Program::by and the one in is_kept.
- A hanging run is still found: LIMIT stays 600 s, the run is killed, and the test fails with that reason. output_of asserts it too, so compile.rs gains it.
- HELD counts for each thread, so cases that run side by side do not disturb each other.

