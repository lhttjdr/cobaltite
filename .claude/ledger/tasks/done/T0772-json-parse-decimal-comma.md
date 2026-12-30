---
id: T0772
title: Enterprise COBOL - JSON PARSE and JSON GENERATE under DECIMAL-POINT IS COMMA
state: dropped
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 0
depends: [T0763]
claims: []
commits: []
---

## Brief

Enterprise COBOL 6.5 Language Reference (SC27-8713-04) pp. 405-407: comma and period change roles in JSON strings; JSON numbers always use the period. No code for it found in cobaltite-ir/src/markup.rs and cobaltite-description/src/markup.rs. First prove it with a program in run and Java, check the 6.1-6.4 text, then fix with tests. Same check for XML GENERATE (pp. 502-503 do not settle it).

## Time

## Log
- 2026-12-30 13:10 task-investigator: study: no defect of 6.2 to 6.4, whose page takes digits only; the comma is of 6.5, which is no dialect here (T0331). Dropped. studies/T0772.md.

- 2026-12-26 21:09 pm: created from T0763.

## Result
No defect: run and Java follow the page of 6.2 to 6.4 (digits only) and the period of JSON GENERATE. What 6.5 adds goes to T0331.

## Notes for others
- 2026-12-30 pm: dropped: the 6.2 to 6.4 pages take digits only (studies/T0772.md); 6.5 is T0331.
