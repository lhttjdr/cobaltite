---
id: T1257
title: "Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign"
short: "Java：组的初值带负零时丢掉负号"
state: running
priority: high
size: S
estimate_h: 1.5
depends: [T0614]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 17:36
---

## Brief

On main with plain --dialect MF: Java shows '    0' where run stops at UAR022 (row HIT-199, defect). Which readers of such bytes in Java do the same (MOVE, DISPLAY, compare, by group, REDEFINES, file)?
