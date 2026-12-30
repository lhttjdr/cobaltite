---
id: T1257
title: "Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign"
short: "Java：组的初值带负零时丢掉负号"
state: review
priority: high
size: S
estimate_h: 3
depends: [T0614]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:39
---

## Brief

On main with plain --dialect MF: Java shows '    0' where run stops at UAR022 (row HIT-199, defect). Which readers of such bytes in Java do the same (MOVE, DISPLAY, compare, by group, REDEFINES, file)?

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)

## Log

- 2026-12-30 18:39: study: two roots. assigned.rs:122 (field by its value loses the sign; also `000000+` for `000000-` without an edited item) and areas.rs:301 (group with an unused REDEFINES in it loses a VALUE that is no number, MF, IBM, GC). Not cured by 302/303. 1 h, one slice with T1258. Decision D1. studies/T1257.md, selfcheck/T1257-points.md, T1257-matrix.tsv.
