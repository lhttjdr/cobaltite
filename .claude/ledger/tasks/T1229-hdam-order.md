---
id: T1229
title: "DL/I: HDAM roots are sorted by key on reading, the guide and IMS13 p. 15 say the order of the records"
short: "DL/I：HDAM 根段按键排序，应保持记录顺序"
state: todo
priority: medium
size: S
estimate_h: 1
depends: [T1182]
claims: []
progress: 0
updated: 2026-12-30 14:00
kind: code
phases: [study, design, code, unit]
---

## Brief

Tree::new passes random = false. GN gives an order that nobody knows, without a word. docs/execution/dli.md:131 is right.
