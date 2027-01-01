---
id: T1334
title: Java differs from run in random programs of other seeds: keyed files and a cut number
short: Java：换随机数后发现的两处结果不同
state: ready-to-merge
updated: 2027-01-01 01:33
priority: high
size: S
estimate_h: 1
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

On main too (found with delivery 307): cargo test -p cobaltite-java --test random with seed 1001 and 2001 keyed: run shows a last digit of 2, Java 1; seed 9001 data: run p0000, Java 00000. Find which is right by the page or cobc, correct it; then let the test take more seeds at the integration (say 5), as one seed hid them.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1334.md: run is right in both by cobc 3.2; two roots: KeyedFile.java:3576 (REWRITE without a record, alternate key taken: 22), and the minus sign of a zero (HIT-176, HIT-177). The one pool run tested nothing (wrong path of the test binary in my script); seeds tried here with a copy of the generators.
- 2026-12-31 23:16 internal-designer: design in design/files.md, rows FILES-1500 to 1508, probe rewrite-taken-key (branch t1334). One question for WRITE and both REWRITE states: would_double / wouldDouble. Tried in Java: equal to cobc in all lines but the free changed key (cobc 00, here 21: defect FILES-1504). Guide row in selfcheck/T1334-logs/with-the-code.md.
- 2026-12-31 23:47 java-engineer: code, cases, tests and docs written on t1334 (batch308 joined, 17798b3b8c); the runtime and the crate compile; waiting for a place in the pool.
- 2027-01-01 01:58 java-engineer: code review passed; design lines corrected (9f0bdd860d); unit test green, selfcheck/T1334-logs/unit.log.

## Time

- 2026-12-31 22:29 → 2026-12-31 23:16 internal-designer (design; the three tasks T1334, T1336, T1291 together, 47 min)
- 2026-12-31 23:30 → 2027-01-01 00:35 java-engineer (66 min, for T1291, T1334, T1336 together)
- 2027-01-01 00:51 → 2027-01-01 01:41 java-engineer (50 min, for the three together, most of it waiting for the pool)
- 2027-01-01 01:51 → 2027-01-01 01:58 java-engineer (corrections and unit test, the three together)

## Result

- Commit 7e9b4892e5 in t1334. REWRITE of GnuCOBOL which would double a key: 22, by one question in keyed.rs and KeyedFile.java; random keyed is green with the seeds 1, 1001, 2001, 3001.
- Affected: GnuCOBOL programs which look for 21 after such a REWRITE; told in docs/using/other-results.md. No program of results_of_run changed.
- Tests (raw logs in selfcheck/T1334-logs): precheck of f76ca7929 against 6433c349e: ok, all steps; 35 further results green, none red; three_ways 2241 programs of the task, none wrong.
- Open: FILES-1504 stays a defect, marked wrong in the three ways; seed 9001 of data is T1371.

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2026-12-31 22:28 pm: also the sequential REWRITE with a changed prime key and a taken alternate key (cobc 22; run, compiled, Java 21), 1 h together.
- 2026-12-31 23:18 pm: FILES-1503 yes: a changed prime key which another record has gives 22; the record read stays (cobc loses it: not copied, said in the guide).
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
