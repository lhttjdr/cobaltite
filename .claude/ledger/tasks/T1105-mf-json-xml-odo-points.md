---
id: T1105
title: MF JSON and XML: URR060 at unguaranteed, and what UXJ031 rests on
short: JSON/XML 与可变表的未定点
state: planned
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [T1078]
claims: []
progress: 0
batch: 295
---

## Brief

1. URR060=unguaranteed does not help JSON and XML: their own check of each table still ends the run (interpreter, native, Java). Shall it follow the point? 2. UXJ031 cites two rules of HRLHLHPDF40F, but the rule of NOODOSLIDE now decides the length elsewhere (af483a839): read again whether it is settled. Rows in design/cases/json-after-odo.tsv, tests in the three ways, guide json-tables.md.

## Log

## Time

## Result

## Notes for others
