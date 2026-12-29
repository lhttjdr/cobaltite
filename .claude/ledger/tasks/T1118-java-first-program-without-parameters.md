---
id: T1118
title: Java goes on with empty parameters where run ends: the first program has USING and is run without them
short: Java：首个程序缺少参数时应停止
state: running
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

Wrong result: Java exit 0, run ends with 'P is used, but the program was called without it' (exit 3). 137 lines of three_ways/differences.tsv have this cause. First version f206bc639 (taken back from batch 294), returned by the review: see the note to a41397, points in the review of 2026-12-29 12:12 (ADDRESS OF, UNSTRING, STRING overflow, SIZE ERROR are not reached; FILE STATUS, RELATIVE KEY, ASSIGN are missed; READ INTO AT END in the guide).

## Log

## Time

## Result

## Notes for others
