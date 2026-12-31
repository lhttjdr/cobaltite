---
id: T1334
title: Java differs from run in random programs of other seeds: keyed files and a cut number
short: Java：换随机数后发现的两处结果不同
state: doing
priority: high
size: S
estimate_h: 1
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
depends: []
claims: []
progress: 0
batch: -
---

## Brief

On main too (found with delivery 307): cargo test -p cobaltite-java --test random with seed 1001 and 2001 keyed: run shows a last digit of 2, Java 1; seed 9001 data: run p0000, Java 00000. Find which is right by the page or cobc, correct it; then let the test take more seeds at the integration (say 5), as one seed hid them.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1334.md: run is right in both by cobc 3.2; two roots: KeyedFile.java:3576 (REWRITE without a record, alternate key taken: 22), and the minus sign of a zero (HIT-176, HIT-177). The one pool run tested nothing (wrong path of the test binary in my script); seeds tried here with a copy of the generators.

## Time

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2026-12-31 22:28 pm: also the sequential REWRITE with a changed prime key and a taken alternate key (cobc 22; run, compiled, Java 21), 1 h together.
