---
id: T0909
title: Values the pages call undefined which we give without a word (HOSTFD, SQLERRD(3), INTO targets), and two hard links to one file
short: 手册说未定义却给了值
state: planned
priority: high
owner: runtime-engineer
worktree:
branch:
depends: [T0873, T0670]
claims: []
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

From the review of T0873 (its task file, "Review 1", points 1, 2, 3, 5), each with its page:

1. HOSTFD: the rest of the record area after a shorter record is filled with spaces; the page says undefined. The same rule as `run.files.rest-of-area`.
2. SQLERRD(3) keeps its value after a failed statement; undefined, except for an error in a table operation (Guide 10.2, 8-9). Compare the refusal USQ035.
3. Targets of SELECT INTO after NO_DATA_FOUND and TOO_MANY_ROWS in the interpreter: undefined (LR 23, 7-2); measured at Oracle Database Free: a registered point with `measured`.
4. Two hard links to one indexed file (two runs, or two SELECTs) open side by side and lose changes; a symbolic link gives 9/065. One file by device and inode where the system tells them. The data files of OpenTP1 too (T0670 tells it as a limit).

1 to 3 by the policy for points no manual settles (design/unspecified-behaviour.md): run, compiled and Java the same.

## Cases

## Log

## Result
