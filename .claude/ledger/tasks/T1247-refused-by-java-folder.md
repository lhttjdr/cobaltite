---
id: T1247
title: "check --for: java is missing in refused_by when another file of the folder cannot be parsed"
short: "check --for java：文件夹里另有文件读不懂时漏报 Java 拒绝"
state: todo
priority: medium
size: S
estimate_h: 1
depends: []
claims: []
progress: 0
updated: 2026-12-30 14:41
kind: code
phases: [study, design, code, unit]
---

## Brief

refusals.rs all_analysed gives java nothing once one file (a copybook that is only a part) cannot be parsed. Case 87 of it/B301.md; defect row in program-structure.tsv.
