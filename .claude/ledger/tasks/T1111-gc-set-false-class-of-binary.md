---
id: T1111
title: GnuCOBOL: SET TO FALSE, WHEN NUMERIC and NUMERIC of a binary item are refused, cobc runs them
short: GC：SET TO FALSE、二进制项 NUMERIC 被拒
state: todo
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: [T0928]
claims: []
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

Measured with cobc 3.2 (default, mf, ibm) by the reviewer of T0928: SET YES TO FALSE gives the FALSE value, EVALUATE … WHEN NUMERIC works, COMP-5 NUMERIC gives true also with 20000 in PIC S9(4). Cobaltite refuses them for GC. Rows, run, compiled and Java.

## Log

## Time

## Result

## Notes for others
