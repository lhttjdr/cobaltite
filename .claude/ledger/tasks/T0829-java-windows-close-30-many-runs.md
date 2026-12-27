---
id: T0829
title: Java on Windows - CLOSE gives status 30 when several runs start at once on one relative file
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: []
claims: [closing and replacing of files in the Java runtime, two_runs.rs]
commits: []
---

## Brief

GitHub Actions run 52040938324 of main 56246a6e8 (Windows): `many_runs_at_once_lose_nothing_bkfhfhshafs002`, two_runs.rs:970, Java: "00 30" instead of "00 00", so WRITE worked and CLOSE did not: the record may be lost. Find the cause (likely: the finished file is put in place while another process has it open to look at it, which Windows refuses). Correct it in the Java runtime; look whether the Rust runtime can meet the same (one_path.rs, run_lock) and whether any status 30 leaves the old file whole. No longer waiting to hide it: a wait is right only where Windows itself gives a passing error, bounded and with a reason.
two_runs took 1,937 s of the 70 minutes of that run: shorten it without losing a case (processes in parallel, fewer rounds on CI, or one way per case where the ways do not matter).

## Time

## Log

- 2026-12-27 13:01 pm: created from the red run of GitHub Actions.

## Result

## Notes for others
