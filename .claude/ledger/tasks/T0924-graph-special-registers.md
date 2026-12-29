---
id: T0924
title: Graph - special registers, CD items and parameters nowhere told
short: 图：特殊寄存器等缺失
state: review
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0924-graph-registers
branch: t0924-graph-registers
depends: [T0923, T0878]
claims: []
size: M
estimate_h: 4
progress: 25
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defect 2 (high: RETURN-CODE after CALL, EIB fields, SORT-RETURN, XML-CODE, SQL descriptors); then 3, 6, 7, 9, 10. What stays unknown is told as `unknown` in the output.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

DFL-586 to 631 (46 rows, 116 lines) in `design/cases/dataflow.tsv` and `tests/graph/cases` of the worktree, uncommitted; the rules in `design/dataflow.md`, "Special registers and CD areas". Copy: ~/.cobaltite/patches/T0924-cases.patch on 569d9b11d.

## Time

- 2026-12-29 11:25 → 11:41 runtime-engineer (code only)

## Log

- 2026-12-29 11:41 runtime-engineer: cases and design written from the manuals, no product code. The states come from the old binary of 00:53 (main before batch 292) through a script of mine, not from the test: 94 lines defect, 22 ok; `graph_cases` on the base has to confirm them. All 46 programs are read without an error by it. Waits for the review of the table.
- For the review: is a register an item only where the program names it; `told ...=register` for registers whose writers are not known; the buffer of LOB READ as in and out (guide 13-15).
- LINK COMMAREA of defect 10 already holds (DFL-614). With the code the lines registers, communication, sql-context, sql-locators, allocate, windows, exec-dli, link-commarea and section-parameters leave known.tsv.

## Result
