---
id: T1226
title: "READ INTO: a group into a JUSTIFIED item is aligned left, MOVE of the same group right"
short: "READ INTO：组项目送入 JUSTIFIED 字段对齐方向错"
state: running
priority: high
size: S
estimate_h: 1.25
depends: [T0948]
claims: []
batch: 304
progress: 15
updated: 2026-12-30 18:49
---

## Brief

FILES-326, 329, 332 pin it. A group move is an alphanumeric move (LR 6.5 p. 418; HRLHLHPDFA02), JUSTIFIED aligns right (p. 203). IBM, MF, HOSTFD, ISO; NOIOCONV not tried. Cause as_group(to) in got_record. docs/using/read-into.md:14 in en, zh, ja.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1226.md, points, matrix. Any record, not only a group; also NOIOCONV with READ INTO and WRITE FROM. One slice, 1.25 h. Handed in at the gate, 18:52.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
