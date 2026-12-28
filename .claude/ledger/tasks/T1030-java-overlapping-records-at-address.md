---
id: T1030
title: Java: STRING and MOVE between records which overlap at an address
short: Java：同址重叠记录的 STRING 与 MOVE
state: running
priority: high
size: S
estimate_h: 7
owner: java-engineer
worktree: ../koopa-rs-t1030-java-overlap-at-address
branch: t1030-java-overlap-at-address
depends: [T1011]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Two silent differences from run inside one program, without a CALL, found by T1011: IBM STRING into a record at the address of its source gives another result in Java; MF MOVE between two such overlapping records goes on in Java where run stops. A check at run time is needed, as refusing every possible overlap would refuse right programs. Look at every statement where run has a rule on overlap (MOVE, STRING, UNSTRING, INSPECT, INITIALIZE, READ INTO, SORT, group MOVE by reference modification). Rows first.

## Log

- 2026-12-29 08:05 Interrupted for the returns of T0883 and T1011. Worktree made on the older patches, nothing of its own in it: to be put on the T1011 tree on batch293. First comparison of run and old Java (scratch T1030/a/m.py, first.txt; GC still to run, its name is GC), with b at the address of a part of x. Other results in Java, IBM and MF: STRING whose later items or delimiter are in the target, and STRING with the pointer in the target; `MOVE x TO b y` and `MOVE b TO x y` (the source is taken again after the first target); MOVE of a function to several; MOVE of a number to an edited item at its own address, then DISPLAY of the source, which Java stops at. MF: each MOVE forward, also of groups, parts and justified items, where run stops. Same: MOVE back, UNSTRING, INSPECT, INITIALIZE as far as tried.

## Time

- 2026-12-29 07:45 → 07:50 java-engineer (rows not written yet)

## Result

## Notes for others
