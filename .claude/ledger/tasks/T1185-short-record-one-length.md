---
id: T1185
title: "IBM: the rest after a shorter record of a file with one length is undefined too"
short: "IBM：定长记录读短时，剩余字节未定义"
state: todo
priority: high
size: S
estimate_h: 1.5
depends: [T1184]
claims: []
progress: 0
updated: 2026-12-30 13:03
parent: T0048
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 2 of studies/T0048.md, after slice 3 (section 9 says why). Speed of compiled programs: section 9.
- 2026-12-30 pm: wrong result today, found by the feasibility of T0948: IBM, short record of a file with ONE COMP description, plain READ and MOVE gives 892739616, status 0, run and Java (scratch-moved/feas-1230). So high.
