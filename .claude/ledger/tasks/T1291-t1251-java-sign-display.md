---
id: T1291
title: T1251 S1j: Java signed DISPLAY sign-in-front under URR070
short: Java：URR070 带符号 DISPLAY 符号在前
state: doing
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
parent: T1251
depends: [T1251]
claims: []
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

From T1251 S1 (Hitachi execution rules lines 7+8): Java puts the sign in front for Last/First/Leading (not Trailing separate; minus zero and packed included) where run does; ~1-1.5 h; page candidates and points in selfcheck/T1251-points.md; Java parity with T1251 S1's other rows.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1291.md: Java refuses, it shows nothing wrong; one branch (texts.rs:1245) for Hitachi URR070, IBM DISPSIGN(SEP) and Micro Focus DISPSIGN"SEP".

## Time

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
