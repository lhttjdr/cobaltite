---
id: T0875
title: Test two_files_on_one_path_refused_ufi024 (Java) fails now and then
short: 偶尔失败的 Java 测试
state: planned
priority: high
owner:
worktree:
branch:
depends: T0859, T0670
claims:
size: S
estimate_h: 1
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Once in a full run of the Java micro_focus tests (T0858, 2026-12-29, shared pool machine) the files of run and Java differed; three whole runs and two single ones after it passed. The commits of T0858 do not touch files or locks (second review, 01:02).

Find out whether the test (a shared path, two programs at once) or the program (a lock or a write order in the Java runtime or in run) is at fault: the first is a correction of the test, the second a wrong result. Run it many times under load on a pool machine. No retry in the test.
After T0859 and T0670, which change the same files (`one_path`, `CobolFile.java`).
