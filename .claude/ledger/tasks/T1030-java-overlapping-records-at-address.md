---
id: T1030
title: Java: STRING and MOVE between records which overlap at an address
short: Java：同址重叠记录的 STRING 与 MOVE
state: running
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: [T1011]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Two silent differences from run inside one program, without a CALL, found by T1011: IBM STRING into a record at the address of its source gives another result in Java; MF MOVE between two such overlapping records goes on in Java where run stops. A check at run time is needed, as refusing every possible overlap would refuse right programs. Look at every statement where run has a rule on overlap (MOVE, STRING, UNSTRING, INSPECT, INITIALIZE, READ INTO, SORT, group MOVE by reference modification). Rows first.

## Log

## Time

## Result

## Notes for others
