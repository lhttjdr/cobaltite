---
id: T1215
title: "Java, Micro Focus: CALL ... RETURNING an item without an address runs the called program first"
short: "Java：RETURNING 目标无地址时先跑了子程序才停"
state: running
priority: high
size: S
estimate_h: 1
depends: []
claims: []
progress: 0
batch: 302
updated: 2026-12-30 13:40
---

## Brief

Slice 3 of studies/T1125.md (H2), with its section Feasibility: only Micro Focus, only after the program called is found, so ON EXCEPTION still works. run and compiled stop before the CALL.
