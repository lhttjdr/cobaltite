---
id: T1324
title: Java refuses a statement which REPLACE writes twice
short: Java：REPLACE 把语句写两遍时被误拒
state: todo
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: [T1316]
claims: []
progress: 0
batch: -
---

## Brief

CPT-020 of design/copied-text.md (branch t1306): REPLACE whose text has the statement twice: two statements at the same place of the source; run executes both.

Wrong result too (CPT-043): with REPLACE which writes the same WHEN into two EVALUATE, Java takes the wrong branch without a word.

## Log

## Time

## Result

## Notes for others
