---
id: T0925
title: Graph - groups with DEPENDING ON, INVOKE of intrinsic classes, ACCEPT on the screen, SORT and FILE STATUS
short: 图：剩余数据流差异
state: dropped
priority: medium
owner: runtime-engineer
worktree: 
branch: 
depends: [T0924, T0880]
claims: []
size: M
estimate_h: 4
progress: 0
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defects 4, 5, 8, 11, 12, 13; 4 and 5 together with T0880.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

## Time

## Log

- 2026-12-29 pm: joined to T1123 (same root); its brief, rows and pages count there.

## Result

- From review 2 of T0878: SORT sets FILE STATUS only at its own node; a status item which the input procedure also sets for another file hides the one of GIVING. No row yet.
