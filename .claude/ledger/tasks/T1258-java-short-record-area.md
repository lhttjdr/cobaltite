---
id: T1258
title: "Java, Micro Focus: a fixed file without ADVANCING, RECORDING MODE F and OCCURS DEPENDING ON: spaces behind a short record where run writes the bytes of the area"
short: "Java：定长文件短记录补空格而非记录区内容"
state: review
priority: high
size: S
estimate_h: 2
depends: [T1217]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:39
---

## Brief

Tried on main's program by T1217: wrong bytes without a word. See the other ways to a short record in a fixed file; writeWhole of CobolFile. Three smaller findings of T1217 by reading are in its log.

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)

## Log

- 2026-12-30 18:39: study: files.rs:171 does not ask for OCCURS DEPENDING ON. Also without RECORDING MODE F, IBM, ISO 1985, relative, indexed, FROM, REWRITE. Not cured by 303. 1 h, one slice with T1257, after T1217. studies/T1258.md, selfcheck/T1258-points.md, T1258-matrix.tsv.
