---
id: T1243
title: "Java: a parameter never named: OCCURS UNBOUNDED (javac refuses), USING beyond the storage at its address (runs where run stops)"
short: "Java：未使用的参数（无界表、越界地址）"
state: open
priority: medium
size: S
estimate_h: 2
depends: [T1215,T1232]
claims: []
progress: 0
updated: 2026-12-30 15:58
---

## Brief

Rows CALLS-1478, 1479 marked defect in T1215; areas.rs:398 is the second place (USING) of the kind which sharing.rs find_shared had.
