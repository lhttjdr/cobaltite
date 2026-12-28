---
id: T0944
title: Compiled programs died with a segfault at address 0 once, in a two_runs test at high load
short: 编译版偶发崩溃
state: dropped
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
depends: [T0859]
claims: []
progress: 0
---

## Brief

`two_runs`, `sequential_file_of_a_run_which_was_first_hrlhlhpdf209_hrlhlhpdfa07`: at a load of about 80 the compiled programs died; the kernel log has three segfaults at address 0, no out-of-memory kill; 8 later runs passed. T0859 does not touch sequential files. Details: Result of tasks/T0859-*.md.

Find the cause: read the paths of the compiled runtime that return a null pointer (failed allocation, open, lock, start of the program while its file is still written), run the test many times under load with core files kept, correct it at its source. A crash is never the answer to a failed call: it is an error with its message. Done: cause named, a test that forces it, corrected in every way it touches.

## Time

## Log

## Result

Cause found: see below.

## Notes for others

Dropped: no defect of the product. The PM ran `strip` over the build folders of i-0df59ad9d056aa3b5 at 18:25:45 UTC and then of i-066288a22ad88002b, while builds and tests used them; it rewrites shared libraries in place, and the programs which had them loaded jumped to address 0. rustc crashed nine times between 18:25:51 and 18:27:18 on the first, the compiled programs of T0859 at 18:27:50 on the second. The script is removed.
