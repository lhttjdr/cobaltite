---
id: T1336
title: Java ends with an error where READ of a cut-off last record gives 04
short: Java：读到被截断的最后一条记录时报错退出
state: doing
priority: high
size: S
estimate_h: 2.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the design of T1317: ISO 1985 (similar with GnuCOBOL): run and compiled give status 04, Java ends the run with an error.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1336.md: run is right (X3.23-1985 VII-3, cobc 3.2); Java stops on purpose, CobolFile.java:6781 and files.rs:518, all fixed files of GC and ISO:1985.

## Time

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
