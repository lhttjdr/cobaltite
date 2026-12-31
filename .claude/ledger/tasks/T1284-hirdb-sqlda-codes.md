---
id: T1284
title: "HiRDB: an SQLDA has data codes of its own (INTEGER 240, SMALLINT 244, VARCHAR 192), not 500, 496, 448"
short: "HiRDB：SQLDA 用它自己的类型码"
state: todo
priority: medium
size: S
estimate_h: 3
depends: [T1250]
claims: []
progress: 0
updated: 2026-12-30 20:54
kind: code
phases: [study, design, code, unit]
---

## Brief

HiRDB 10 UAP guide, 8.2.11 (little-endian on Linux and Windows, big-endian with -Xb) and Appendix B.1; pages in ~/.cobaltite/scratch-moved/T1250/hirdb. To design: its codes, -Xb, what a program with 500 gets (no code of HiRDB). Until then little-endian is refused by USQ142 with the right words and big-endian goes on as today.
