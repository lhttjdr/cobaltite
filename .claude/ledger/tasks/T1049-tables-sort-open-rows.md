---
id: T1049
title: Tables and SORT: the rows still marked defect after T0980
short: 表与 SORT：余下的缺陷
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1049-open-rows
branch: t1049-open-rows
depends: [T0980]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 0
started: 2026-12-29 08:43
updated: 2026-12-29
batch: 294
---

## Brief

TABLE-009, 055, 104, 190, 191, 196, 197, 215, 229, 263 to 265 of design/cases/tables-sort.tsv: correct run and compiled, silent wrong results first.

## Log

- 2026-12-29 09:05 The joined tree is written: ~/.cobaltite/patches/batch294/join-tables/ 01 to 05 and tests.txt; worktree koopa-rs-join-tables-294 (applied, not committed), the steps as commits up to 1a5363d84f55fa1bd5fd4f5c77deddeab6272999. Nothing compiled or tested. metadata VERSION 41. T0893 and T0979 are two steps together (audit and code, then their review), as they were corrected together.

## Time

- 2026-12-29 08:43 → 09:05 runtime-engineer (the the joined tree of T0979, T0893, T1014, T0980, T0984, and the review of T0980; no machine)
- 2026-12-29 09:05 → (open) runtime-engineer (the rows of this task; no machine)

## Result

## Notes for others
