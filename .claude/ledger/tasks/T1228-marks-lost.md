---
id: T1228
title: "Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT ... FROM ENVIRONMENT (Micro Focus)"
short: "未定义字节的标记丢失：CANCEL 后、RETURNING 后"
state: doing
priority: high
size: M
estimate_h: 4
depends: [T0048]
claims: []
progress: 0
updated: 2026-12-31 21:18
kind: code
phases: [study, design, code, unit]
---

## Brief

Found by T0048 slice 1 (task file, Notes for others). Undefined bytes are then shown in silence. Beside it: a GLOBAL file stops every CALL, also of a program that is not contained; a record with OCCURS DEPENDING ON passed BY REFERENCE stops after a shorter record (LR p. 206).
- From T1125 (2026-12-30): before SORT, MERGE, RETURN, screen, message and report statements, FREE, SET pointer UP BY and CANCEL all marks of the program go, so a later use is silent. Rule: a mark goes only where and when a value is stored (design/checks-of-operations.md, section 5). CALL RETURNING after ACCEPT … FROM ENVIRONMENT (Micro Focus) and INVOKE: not covered by T0048.
- Also (T1125, review 6): XML PARSE (End::XmlEvent; XP.cbl) and PERFORM of a section with parameters (SaveFrame, RestoreFrame; PS1.cbl) let all marks go; programs in ~/.cobaltite/scratch-moved/T1125.
