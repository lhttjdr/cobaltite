---
id: T1336
title: Java ends with an error where READ of a cut-off last record gives 04
short: Java：读到被截断的最后一条记录时报错退出
state: doing
updated: 2027-01-01 01:33
priority: high
size: S
estimate_h: 2.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
depends: []
claims: []
progress: 70
batch: -
---

## Brief

Found by the design of T1317: ISO 1985 (similar with GnuCOBOL): run and compiled give status 04, Java ends the run with an error.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1336.md: run is right (X3.23-1985 VII-3, cobc 3.2); Java stops on purpose, CobolFile.java:6781 and files.rs:518, all fixed files of GC and ISO:1985.
- 2026-12-31 23:16 internal-designer: design in design/files.md, rows FILES-1510 to 1527, probe short-last-record (branch t1334). over(area_text) with a field, keepsRecord() without, one area for SAME RECORD AREA. y1 (REWRITE FROM) and 40 more programs tried in Java, equal to run in GC and ISO:1985. Guide texts in selfcheck/T1336-logs/with-the-code.md.
- 2026-12-31 23:47 java-engineer: code, cases, tests and docs written on t1334 (batch308 joined, 17798b3b8c); the runtime and the crate compile; waiting for a place in the pool.

## Time

- 2026-12-31 22:29 → 2026-12-31 23:16 internal-designer (design; the three tasks T1334, T1336, T1291 together, 47 min)
- 2026-12-31 23:30 → (open) java-engineer (code of T1291, T1334, T1336 in one session from 23:29)

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
