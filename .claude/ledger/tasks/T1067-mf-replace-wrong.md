---
id: T1067
title: REPLACE and COPY REPLACING - silent wrong results
short: REPLACE/COPY：无提示的错误结果
state: planned
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree:
branch:
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (replacing)]
progress: 0
batch: 294
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). REPLACE runs into the next program, into comment-entries and EXEC SQL; ':' in pseudo-text does not match; ==>== changes >=. REPLACE on EXEC SQL (PCS-004, 005) is drawn from the order of precompiler and compiler: search a page first, else a registered point. Also: an apostrophe in /* it's */ inside EXEC SQL is refused though valid.

## Log

## Time

## Result

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).
