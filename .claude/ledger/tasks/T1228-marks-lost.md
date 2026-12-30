---
id: T1228
title: "Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT ... FROM ENVIRONMENT (Micro Focus)"
short: "未定义字节的标记丢失：CANCEL 后、RETURNING 后"
state: open
priority: high
size: S
estimate_h: 2
depends: [T0048]
claims: []
progress: 0
updated: 2026-12-30 13:57
---

## Brief

Found by T0048 slice 1 (task file, Notes for others). Undefined bytes are then shown in silence. Beside it: a GLOBAL file stops every CALL, also of a program that is not contained; a record with OCCURS DEPENDING ON passed BY REFERENCE stops after a shorter record (LR p. 206).
