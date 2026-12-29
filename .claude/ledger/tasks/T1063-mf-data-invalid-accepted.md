---
id: T1063
title: Data descriptions - forbidden forms executed
short: 数据描述：非法写法未报
state: planned
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1063-295
branch: t1063-295 (on 99a19be37)
depends: [T0917]
claims: [crates/cobaltite-semantics (rules of data descriptions)]
progress: 0
batch: 295
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 45 rows executed without a word. Worst: MOVE to a CONSTANT, REDEFINES past other storage, level 78 LENGTH OF an incomplete group or a later name. Errors of check and run where the page forbids them, per release; docs say who is affected.

## Log

## Time
- 2026-12-29 11:46 → (open) runtime-engineer, code only

## Result

## Notes for others
