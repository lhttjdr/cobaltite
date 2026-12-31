---
id: T1233
title: "ACUCOBOL-GT, RM/COBOL and Hitachi: tab characters are converted into spaces"
short: "ACU、RM、日立：源码里的制表符应补空格"
state: todo
priority: medium
size: S
estimate_h: 1.5
depends: [T1089]
claims: []
progress: 0
updated: 2026-12-30 14:09
kind: code
phases: [study, design, code, unit]
---

## Brief

ACUCOBOL-GT 8.1.3 Reference Manual pp. 2-10, 2-11; 9.2.5 too. We keep x"09" with --dialect ACU --rules MF.
- Widened 2026-12-30: RM/COBOL (User`s Guide 12, p. 150; stops 8, 12 and on to 72) and Hitachi (3021-3-602-50, p. 741): SRL-022, 023; ACUCOBOL-GT SRL-024. RM and Hitachi are used: a change must not stop a program.
