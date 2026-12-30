---
id: T1226
title: "READ INTO: a group into a JUSTIFIED item is aligned left, MOVE of the same group right"
short: "READ INTO：组项目送入 JUSTIFIED 字段对齐方向错"
state: running
priority: high
size: S
estimate_h: 1
depends: [T0948]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 13:56
---

## Brief

FILES-326, 329, 332 pin it. A group move is an alphanumeric move (LR 6.5 p. 418; HRLHLHPDFA02), JUSTIFIED aligns right (p. 203). IBM, MF, HOSTFD, ISO; NOIOCONV not tried. Cause as_group(to) in got_record. docs/using/read-into.md:14 in en, zh, ja.
