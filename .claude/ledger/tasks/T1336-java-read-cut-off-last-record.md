---
id: T1336
title: Java ends with an error where READ of a cut-off last record gives 04
short: Java：读到被截断的最后一条记录时报错退出
state: ready-to-merge
updated: 2027-01-01 01:33
priority: high
size: S
estimate_h: 2.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
depends: []
claims: []
progress: 100
batch: 310
sprint: 2027-01-01
---

## Brief

Found by the design of T1317: ISO 1985 (similar with GnuCOBOL): run and compiled give status 04, Java ends the run with an error.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1336.md: run is right (X3.23-1985 VII-3, cobc 3.2); Java stops on purpose, CobolFile.java:6781 and files.rs:518, all fixed files of GC and ISO:1985.
- 2026-12-31 23:16 internal-designer: design in design/files.md, rows FILES-1510 to 1527, probe short-last-record (branch t1334). over(area_text) with a field, keepsRecord() without, one area for SAME RECORD AREA. y1 (REWRITE FROM) and 40 more programs tried in Java, equal to run in GC and ISO:1985. Guide texts in selfcheck/T1336-logs/with-the-code.md.
- 2026-12-31 23:47 java-engineer: code, cases, tests and docs written on t1334 (batch308 joined, 17798b3b8c); the runtime and the crate compile; waiting for a place in the pool.
- 2027-01-01 01:58 java-engineer: code review passed; design lines corrected (9f0bdd860d); unit test green, selfcheck/T1336-logs/unit.log.

## Time

- 2026-12-31 22:29 → 2026-12-31 23:16 internal-designer (design; the three tasks T1334, T1336, T1291 together, 47 min)
- 2026-12-31 23:30 → 2027-01-01 00:35 java-engineer (66 min, for T1291, T1334, T1336 together)
- 2027-01-01 00:51 → 2027-01-01 01:41 java-engineer (50 min, for the three together, most of it waiting for the pool)
- 2027-01-01 01:51 → 2027-01-01 01:58 java-engineer (corrections and unit test, the three together)

## Result

- Commit f76ca79290 in t1334. Java goes on after a cut-off last record, for GnuCOBOL and ISO 1985. A fault of the first version (a contained program, index of a file of the outer one) was found by three_ways and corrected: FILES-1519 e, f. An elementary number as record was added to FILES-1525 and the design; SORT puts the kept area aside in write(long, String).
- Affected: Java programs of the two dialects which ended there; told in docs/using/other-results.md.
- Tests (raw logs in selfcheck/T1336-logs): precheck of f76ca7929 against 6433c349e: ok, all steps; 35 further results green, none red; three_ways 2241 programs of the task, none wrong.
- Found: a record which is one POINTER alone gives Java which javac refuses, on main too. NIST in Java was not run here.

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
