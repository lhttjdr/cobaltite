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
progress: 0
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
