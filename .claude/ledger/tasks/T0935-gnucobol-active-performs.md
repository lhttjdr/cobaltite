---
id: T0935
title: GnuCOBOL - a PERFORM left by GO TO stays active, as cobc does
short: GnuCOBOL 未结束的 PERFORM
state: planned
priority: medium
size: S
estimate_h: 1
owner: runtime-engineer
depends: [T0927]
progress: 0
---

## Brief

cobc 3.2 keeps a PERFORM active which was left by GO TO, by default and with `-std=mf`; ours forgets it for the GC dialects. T0927 does it for Micro Focus (rows 147, 148 of design/cases/control-flow.tsv): use the same for GC, in run, compiled and Java, with the values measured on cobc.

## Time

## Log

## Result

## Notes for others
