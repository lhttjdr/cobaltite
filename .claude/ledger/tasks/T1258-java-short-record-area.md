---
id: T1258
title: "Java, Micro Focus: a fixed file without ADVANCING, RECORDING MODE F and OCCURS DEPENDING ON: spaces behind a short record where run writes the bytes of the area"
short: "Java：定长文件短记录补空格而非记录区内容"
state: running
priority: high
size: S
estimate_h: 1.5
depends: [T1217]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 17:45
---

## Brief

Tried on main's program by T1217: wrong bytes without a word. See the other ways to a short record in a fixed file; writeWhole of CobolFile. Three smaller findings of T1217 by reading are in its log.
