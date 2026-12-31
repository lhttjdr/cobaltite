---
id: T1246
title: "GnuCOBOL: operands of INSPECT, UNSTRING and STRING that an earlier one moves (in-turn)"
short: "GnuCOBOL：INSPECT、UNSTRING 的操作数按顺序查找时用错"
state: todo
priority: medium
size: M
estimate_h: 3
depends: [T1125]
claims: []
progress: 0
updated: 2026-12-30 14:40
kind: code
phases: [study, design, code, unit]
---

## Brief

Split off T1125: rows CHK-099 to 117, the steps of first_at_turn for run.string-subscripts = in-turn, UNSTRING with POINTER and TALLYING (cobc 3.2 counts in TN(old K), run in TN(new K)), Java INSPECT TALLYING REPLACING (CHK-117), TWC-050. P18 of selfcheck/T1125-points.md. Design text: branch t1125-design-2, 977fceced.
