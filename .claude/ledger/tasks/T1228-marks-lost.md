---
id: T1228
title: "Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT ... FROM ENVIRONMENT (Micro Focus)"
short: "未定义字节的标记丢失：CANCEL 后、RETURNING 后"
state: doing
priority: high
size: M
estimate_h: 4.5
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

## Log
- 2026-12-31 22:15 task-investigator: study written: studies/T1228.md (after T1125: RETURNING and SET UP BY done; open are 22 operations and 2 ends which forget all marks, INITIALIZE with FILLER, and Java which forgets unknown bytes too: wrong result with Pro*COBOL and HOSTFD, q_cancel). GLOBAL and OCCURS DEPENDING ON proposed for T1184. Programs in ~/.cobaltite/scratch-moved/T1228/p.
- 2026-12-31 22:15 pm: decisions: refusals of GLOBAL and OCCURS DEPENDING ON go to T1184; the loss in Java (Pro*COBOL, EXEC SQL marks after CANCEL) in slice A; slice B in this task; 4 h, after T1125, before T1263 and T1340.
- 2026-12-31 23:12 feasibility-checker: study passed, see "Checked" in studies/T1228.md
- 2026-12-31 23:13 pm: study passed; slice A also: DISPLAY at a position asks as DISPLAY does; FREE and ALLOCATE INITIALIZED take their marks (valid program stops today). ACCEPT at a position stays, told in the guide. 4.5 h with slice B (INITIALIZE, also REPLACING).
