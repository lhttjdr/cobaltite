---
id: T1234
title: "IBM: decimals of the product in DIVIDE ... REMAINDER where d > dmax"
short: "IBM：DIVIDE REMAINDER 小数超过 dmax 时与手册差最后几位"
state: todo
priority: medium
size: S
estimate_h: 1.5
depends: [T1070]
claims: []
progress: 0
updated: 2026-12-30 14:09
kind: code
phases: [study, design, code, unit]
---

## Brief

Programming Guide 6.5 p. 837: i integer and 30-i decimal places; run, compiled and Java carry 0 + 30. NUM-712: .999994000000000001 by the page, .999994000000000000 here.
