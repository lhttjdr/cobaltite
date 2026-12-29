---
id: T1061
title: Data descriptions - silent wrong results
short: 数据描述：无提示的错误结果
state: planned
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [T0917]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). PIC **** BLANK WHEN ZERO shows blanks where the page says asterisks (DAT-108); a pointer without VALUE is not NULL (DAT-054, page marks it ISO2002); PICTURE of a group dropped without a word; analyze --dialect MF without a project gives wrong COMP lengths: find the cause first.

## Log

## Time

## Result

## Notes for others
