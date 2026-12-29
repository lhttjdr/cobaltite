---
id: T1114
title: CICS and DL/I: INTO a group with OCCURS DEPENDING ON uses today's length of the group
short: CICS/DL/I 读入变长组的长度
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1069]
claims: []
progress: 0
batch: 295
---

## Brief

Found by T1069. The length used for INTO (EXEC CICS, DL/I) of an ordinary group with OCCURS DEPENDING ON is the present one, not the maximum. Read the pages first (CICS LENGTH/MAXLENGTH defaults, the rule of a receiving group under ODOSLIDE/NOODOSLIDE, URR069 of T1069), then rows, run, compiled and Java.

## Log

## Time

## Result

## Notes for others
