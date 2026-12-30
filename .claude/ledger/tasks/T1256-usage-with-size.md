---
id: T1256
title: "Micro Focus: USAGE with a size, COMP (4), BINARY (4), COMP-5 (4): valid programs refused or treated otherwise"
short: "Micro Focus：COMP (4)、BINARY (4) 等带长度写法漏处理"
state: running
priority: high
size: M
estimate_h: 3
depends: [T1205]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:12
---

## Brief

Root: lower.rs keeps them as Usage::Other, so every match on Usage misses them. Better one place: usage and size apart. List with lines in tasks/T1205; example: a text item in a group with COMP (4) is refused, COMP allows it.

## Time
- 2026-12-30 18:12 → (open) task-investigator

## Log
- 2026-12-30 18:12 task-investigator: study begun (T1256 and T1253 in one page, studies/T1256.md)
