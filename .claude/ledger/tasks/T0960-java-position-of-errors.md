---
id: T0960
title: Java - the message of a run-time error names another statement than run
short: Java 错误位置与 run 不同
state: planned
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree:
branch:
depends: [T0887]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Two defects found by the comparison of the three ways (T0887, defects 41 and 42, with hashes of the programs):

- What GOBACK GIVING gives back does not fit the item after RETURNING: run names the GOBACK, Java the CALL, sometimes in another file (about 25 programs, MF).
- OPEN, SORT USING, MERGE and OPEN of several files: run names the file or operand, Java the statement (about 45 programs).

A misleading message, so high. Done when the lines of both are gone from `differences.tsv`.

## Log

## Time

## Result

## Notes for others
