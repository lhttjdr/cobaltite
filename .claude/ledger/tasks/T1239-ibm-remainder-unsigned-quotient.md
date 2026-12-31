---
id: T1239
title: "IBM: the remainder for a negative quotient with an unsigned identifier-3 is a point"
short: "IBM：商为负而接收项无符号时的余数，手册未写"
state: todo
priority: medium
size: S
estimate_h: 1
depends: [T0377]
claims: []
progress: 0
updated: 2026-12-30 14:16
kind: code
phases: [study, design, code, unit]
---

## Brief

-7 / 2 into PIC 9(3) gives 003/-001 without a word; with identifier-3 as the quotient it would be -13. Search (6.5 p. 347, 6.4 p. 338, 4.2 p. 352), then a registered point with tests at two levels. Only where the readings differ.
