---
id: T1268
title: "Graph: every place of the grammar without an answer is told as unknown: form (slice 4 of T1187)"
short: "流程图：没分析到的位置一律标明未知"
state: running
priority: high
size: L
estimate_h: 7
depends: [T1187]
claims: []
batch: 304
branch: t1268-places
progress: 30
updated: 2026-12-30 20:18
---

## Brief

Design in design/reads.md on t1187-graph. First count how many of the 271 places have a right answer today: each keeps its arm and gets its line (P28 of T1187); only places without a right answer are open; the list equals what the fallback catches.

## Time

- 2026-12-30 19:11 → 2026-12-30 19:19 design (with T1187, return 2)
- 2026-12-30 20:18 → (open) design, return 2, taken over by internal-designer

## Log

- 2026-12-30 19:19: design in 26f57af0b (t1268-places, on t1187-graph): reads.md, SORT and WAIT in dataflow.md; DFL-1012 to 1027, 1032 to 1034, 1050, RDS-012 to 026. Of the 271 places 76 are none of their own, 113 have an answer today in all or some of their statements, 82 none; for each statement 133 with an answer and 131 without; about 120 stay open.

## Study

studies/T1187.md, sections 3, 4 and 12; the list by statement: selfcheck/T1268-logs/count.txt.
- 2026-12-30 19:29: four points corrected in c3198665e: P2 (DFL-1051), P10 (answers.tsv by the real by_place, RDS-025, 028), P12 (three answers change; BEFORE TIME is none), P14 (28 for the batch); counted again: 125 with an answer, 139 without. Rows DFL-1050, RDS-025, 026 put in: my script had written them into koopa-rs-t1187-graph.
- 2026-12-30 20:14: return 1 answered in c3255c383: P16 (NoUse, 29 places, RDS-029), P17 to P19 (CURSOR, ON EXCEPTION, STATUS of WAIT), P20 (a page or ours for each answer, RDS-030, selfcheck/T1268-logs/answers-by-page.tsv); found: SUPPRESS of JSON PARSE is write today. Submitted again.
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
