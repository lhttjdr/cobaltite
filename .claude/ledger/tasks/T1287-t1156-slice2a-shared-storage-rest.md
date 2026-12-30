---
id: T1287
title: T1156 slice 2a: shared-storage rest, first slice
short: 共享存储重叠判定：第 2a 片
state: running
priority: high
size: S
estimate_h: 4.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1287
branch: t1287
depends: [T1156]
claims: []
progress: 0
batch: 306
---

## Brief

First slice of T1156 (root: one overlap judgement everywhere). Brief: studies/T1156.md section 7 slice 2a and Checked; design page design/shared-storage.md section 12; PM decisions D1(a) all remaining slices, D2 split, D3(a) as cobc by the rule, D4 follow the run (IBM keyed SAME AREA one storage), D5 SHS rows from 151, D6 RM TRAILING is T1204. Neighbours merged in batch 302 (T0048, T1242/T1203, T0948, T1070/T1196/T1211); T1268/T1187/T1271 in items 2b/3/4/5/7/8 wait for their merges.

## Log

## Time
- 2026-12-31 (open) internal-designer

## Result

## Notes for others
