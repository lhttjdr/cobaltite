---
id: T1067
title: REPLACE and COPY REPLACING - silent wrong results
short: REPLACE/COPY：无提示的错误结果
state: running
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree: ../koopa-rs-t1067-replace
branch: t1067-replace
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (replacing)]
progress: 80
batch: 295
updated: 2026-12-29
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). REPLACE runs into the next program, into comment-entries and EXEC SQL; ':' in pseudo-text does not match; ==>== changes >=. REPLACE on EXEC SQL (PCS-004, 005) is drawn from the order of precompiler and compiler: search a page first, else a registered point. Also: an apostrophe in /* it's */ inside EXEC SQL is refused though valid.

## Cases

The RPL, PCS, CPR and SRF-007 rows of design/cases/copy-replace.tsv of the branch, and the programs of docs/using/replace.md.

## Log

- 2026-12-29 10:22 Code, guide (docs/using/replace.md), point USR013 and tests are written; first run 703 passed, 5 failed (2 wrong expectations of the guide test, PCS-009, 2 because Unspecified.java was old), corrected, not tested again, not committed. It holds the diff of T1066 too: commit that first and `git reset --soft` onto it. Src/Unspecified.java has to be generated again. Next: scratchpad t1067/run2.sh, then interp, golden full, three_ways, java micro_focus. Batch 295, no run before 11:40.

## Time

## Result

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).
