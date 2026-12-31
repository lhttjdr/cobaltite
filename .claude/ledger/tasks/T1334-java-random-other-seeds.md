---
id: T1334
title: Java differs from run in random programs of other seeds: keyed files and a cut number
short: Java：换随机数后发现的两处结果不同
state: doing
priority: high
size: S
estimate_h: 2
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

## Time

## Result

## Notes for others
