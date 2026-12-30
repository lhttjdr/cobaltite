---
id: T1268
title: "Graph: every place of the grammar without an answer is told as unknown: form (slice 4 of T1187)"
short: "流程图：没分析到的位置一律标明未知"
state: running
priority: high
size: L
estimate_h: 7
depends: [T1187]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 19:10
---

## Brief

Design in design/reads.md on t1187-graph. First count how many of the 271 places have a right answer today: each keeps its arm and gets its line (P28 of T1187); only places without a right answer are open; the list equals what the fallback catches.
