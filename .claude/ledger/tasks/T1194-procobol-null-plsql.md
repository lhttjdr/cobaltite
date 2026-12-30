---
id: T1194
title: "Pro*COBOL: a NULL host variable that a block only reads keeps its value"
short: "Pro*COBOL：块只读的 NULL 变量被填空格"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:31
---

## Brief

studies/found-2026-12-30.md section 2, No. 8. Prove it first with Oracle Database Free (G9).

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1194.md, 3 h in 2 slices. Database cases are done already (PHV-266, PHV-267); left: the interpreter (blanks) and SQLCODE -1405 for an empty text to a parameter IN. New finding: a prepared CALL with OUT gives nothing back (section 4). Open: web search, one program at Oracle Free, decisions 1 to 4.
