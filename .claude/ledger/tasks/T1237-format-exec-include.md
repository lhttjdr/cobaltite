---
id: T1237
title: "format leaves valid programs unformatted: EXEC SQL INCLUDE LOBM.cpy, REPLACE OFF. behind END-IF without a period"
short: "格式化：INCLUDE 带扩展名、REPLACE OFF 在 END-IF 后不处理"
state: todo
priority: medium
size: S
estimate_h: 1.5
depends: []
claims: []
progress: 0
updated: 2026-12-30 14:15
kind: code
phases: [study, design, code, unit]
---

## Brief

FML-140, FML-141 (defect rows of batch 301; HRLHLHCOMP03). Status 1, did not understand. Look at every reader of a COPY-like name and of REPLACE in the formatter.
