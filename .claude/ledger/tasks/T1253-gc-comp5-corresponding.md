---
id: T1253
title: "GnuCOBOL: PIC X(n) COMP-5 is a number (cobc adds the pair of CORRESPONDING); we skip it"
short: "GnuCOBOL：PIC X(n) COMP-5 按数字处理"
state: running
priority: medium
size: S
estimate_h: 2
depends: [T1143]
claims: []
batch: 304
actual_min: 0
progress: 10
updated: 2026-12-30 18:54
---

## Brief

From the code review of T1143. Ask every statement that takes a number, not only CORRESPONDING; values from cobc 3.2.

## Time
- 2026-12-30 18:44 → (open) feasibility-checker (study and design; T1261, T1256, T1253 together)
- 2026-12-30 18:12 → 2026-12-30 18:43 task-investigator (0 min, counted in T1256)

## Log
- 2026-12-30 18:12 task-investigator: study begun (T1256 and T1253 in one page, studies/T1256.md)
- 2026-12-30 18:43 task-investigator: study handed in: studies/T1256.md (T1253: section 9), selfcheck/T1256-matrix.tsv (371 cells), T1256-points.md. Slices A to F, 8.5 h for both. Progress 10 % = loop 0 of 4. Open: web search for decisions 2 and 4 (no browser in this session)
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
