---
id: T0968
title: Micro Focus directives - valid code refused, and three wrong messages
short: MF 指令：有效代码被拒绝
state: running
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree: ../koopa-rs-t0968-mf-directives-refused
branch: t0968-mf-directives-refused
depends: [T0896]
claims: [directives in crates/cobaltite-grammars, cobaltite-rules]
progress: 0
batch: 294
---

## Brief

Six entries, three of them examples of the pages: CONSTANT EXP_DATE (2024), $set fdclear between two SELECTs, rdw-table (0); and 3 defects of messages. Details with page, expected and place: section Defects of tasks/T0896-audit-mf-directives.md; the rows are in design/cases/mf-directives.tsv of that branch and go from defect to ok.

## Log
- 2026-12-29 06:20 grammar-engineer: started, without a machine. Mine: defects 7 to 15 of T0896 (groups B and C); T0967 has group A, 17 and 18.
- 2026-12-29 06:43 runtime-engineer (T0896): the rows are corrected in 3140a204a (branch t0896-audit-mf-directives); yours besides 7 to 15: defects 20 to 24 and 26 of T0896 (MDR-168 to 170, 065 to 072, 272, 274, 028, 076, 287, 342, 337, 338).

## Time
- 2026-12-29 06:19 → (open) grammar-engineer

## Result

## Notes for others
