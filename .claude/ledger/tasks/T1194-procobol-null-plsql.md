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
branch: t1194-sql
batch: 304
progress: 25
updated: 2026-12-30 19:16
---

## Brief

studies/found-2026-12-30.md section 2, No. 8. Prove it first with Oracle Database Free (G9).

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:16 → (open) procobol-engineer (code; T1194 and T1260 in this time)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1194.md, 3 h in 2 slices. Database cases are done already (PHV-266, PHV-267); left: the interpreter (blanks) and SQLCODE -1405 for an empty text to a parameter IN. New finding: a prepared CALL with OUT gives nothing back (section 4). Open: web search, one program at Oracle Free, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: PCN-040 to 057 in design/procobol-calls-and-nulls.md. Est. 3 h stays (code, Java, docs). Open: one run at Oracle Free (assumption 1), web search.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P19 to P21. The database is right already for an empty text (T0662); only the interpreter is left. No second compilation: it would take the answers which the block needs. Est. 2 h.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.
