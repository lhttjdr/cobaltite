---
id: T1312
title: Java: defects found by the checks probe of T1125 (wrong results without a word)
short: Java：统一检查时查出的错误结果
state: todo
priority: high
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: [T1125]
claims: []
progress: 0
---

## Brief

From differences.tsv and the CHK rows of T1125 (review of 2026-12-31): Java goes on at FUNCTION LENGTH of a bad part and at DIVIDE BY 0 with a missing item (wrong results without a CHK row: they need defect rows), CHK-057, CHK-126, CHK-098 (CALL "NOSUCH" USING E(K) ON EXCEPTION stops, IBM after a shorter record). Compiled: CHK-056 (COMPUTE ... ON SIZE ERROR stops when Q has no address though the statement does not come to it).

## Log

## Time

## Result

## Notes for others
