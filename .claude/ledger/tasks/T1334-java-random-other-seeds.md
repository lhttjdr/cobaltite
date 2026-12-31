---
id: T1334
title: Java differs from run in random programs of other seeds: keyed files and a cut number
short: Java：换随机数后发现的两处结果不同
state: doing
updated: 2027-01-01 01:33
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
depends: []
claims: []
progress: 70
batch: -
---

## Brief

On main too (found with delivery 307): cargo test -p cobaltite-java --test random with seed 1001 and 2001 keyed: run shows a last digit of 2, Java 1; seed 9001 data: run p0000, Java 00000. Find which is right by the page or cobc, correct it; then let the test take more seeds at the integration (say 5), as one seed hid them.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1334.md: run is right in both by cobc 3.2; two roots: KeyedFile.java:3576 (REWRITE without a record, alternate key taken: 22), and the minus sign of a zero (HIT-176, HIT-177). The one pool run tested nothing (wrong path of the test binary in my script); seeds tried here with a copy of the generators.
- 2026-12-31 23:16 internal-designer: design in design/files.md, rows FILES-1500 to 1508, probe rewrite-taken-key (branch t1334). One question for WRITE and both REWRITE states: would_double / wouldDouble. Tried in Java: equal to cobc in all lines but the free changed key (cobc 00, here 21: defect FILES-1504). Guide row in selfcheck/T1334-logs/with-the-code.md.
- 2026-12-31 23:47 java-engineer: code, cases, tests and docs written on t1334 (batch308 joined, 17798b3b8c); the runtime and the crate compile; waiting for a place in the pool.

## Time

- 2026-12-31 22:29 → 2026-12-31 23:16 internal-designer (design; the three tasks T1334, T1336, T1291 together, 47 min)
- 2026-12-31 23:30 → (open) java-engineer (code of T1291, T1334, T1336 in one session from 23:29)

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2026-12-31 22:28 pm: also the sequential REWRITE with a changed prime key and a taken alternate key (cobc 22; run, compiled, Java 21), 1 h together.
- 2026-12-31 23:18 pm: FILES-1503 yes: a changed prime key which another record has gives 22; the record read stays (cobc loses it: not copied, said in the guide).
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
