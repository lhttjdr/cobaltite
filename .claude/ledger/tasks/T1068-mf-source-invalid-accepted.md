---
id: T1068
title: COPY, REPLACE and directives - invalid code accepted, check silent
short: COPY/REPLACE：非法写法未报
state: planned
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree:
branch:
depends: [T0895]
claims: [crates/cobaltite-cobol, crates/cobaltite-semantics]
progress: 0
batch: 294
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). About 15 rows of invalid code accepted, and 4 things which run refuses while check is silent. Do the 4 of check first.

## Log

## Time

## Result

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).
