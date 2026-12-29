---
id: T1066
title: Conditional compilation - silent wrong results
short: 条件编译：无提示的错误结果
state: running
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree: ../koopa-rs-t1066-conditional
branch: t1066-conditional
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (conditional compilation, constants)]
progress: 90
batch: 295
updated: 2026-12-29
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). $IF ignores CONSTANT(n), level 78 and <directive> SET; a condition not understood keeps all branches; >>DEFINE V AS 10 * 2 stays text; digits in quotes are compared as numbers; a missing $END drops the rest of the source. What is not understood must stop with a message, never keep all branches.

## Cases

The MIF, ISC and CPR rows of design/cases/copy-replace.tsv of the branch.

## Log

- 2026-12-29 10:22 All code, docs and tests are written; the version before the change of USR012 passed (70 result lines, 1907 passed, golden full and three_ways with it). After it: $ELSE or $END without $IF is ignored with COBCH0650, USR012 is retired, and conditions are told without preprocessing too (cobaltite-backend). Not tested yet, not committed (HEAD is cf6c13f8f, the commit of T0895). Src/Unspecified.java has to be generated again. Next: scratchpad t1066/run6.sh <machine>, commit, precheck.sh 6392beb6e. Batch 295, no run before 11:40.

## Time

- 2026-12-29 09:15 → runtime-engineer, together with T1067

## Result

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).
