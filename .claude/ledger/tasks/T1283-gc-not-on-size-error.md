---
id: T1283
title: "GnuCOBOL: NOT ON SIZE ERROR alone stores the cut result in every arithmetic statement (second slice of T1270)"
short: "GnuCOBOL：只写 NOT ON SIZE ERROR 时应存截断的结果"
state: todo
priority: medium
batch: 304
branch: t1256-usage
size: S
estimate_h: 1.5
depends: [T1270]
claims: []
progress: 0
updated: 2026-12-30 20:47
parent: T1270
kind: code
phases: [study, design, code, unit]
---

## Brief

Rule 3 of the design of T1270 and the part of rule 1 with this phrase (67fad53ba in t1256-usage): NUM-759, NUM-760, that part of NUM-748. Also COMPUTE, MULTIPLY, DIVIDE; a line of its own in the guide.
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
