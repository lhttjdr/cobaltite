---
id: T1291
title: T1251 S1j: Java signed DISPLAY sign-in-front under URR070
short: Java：URR070 带符号 DISPLAY 符号在前
state: doing
updated: 2027-01-01 01:33
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1334
branch: t1334
parent: T1251
depends: [T1251]
claims: []
progress: 70
kind: code
phases: [study, design, code, unit]
---

## Brief

From T1251 S1 (Hitachi execution rules lines 7+8): Java puts the sign in front for Last/First/Leading (not Trailing separate; minus zero and packed included) where run does; ~1-1.5 h; page candidates and points in selfcheck/T1251-points.md; Java parity with T1251 S1's other rows.

## Log

- 2026-12-31 22:14 task-investigator: study in studies/T1291.md: Java refuses, it shows nothing wrong; one branch (texts.rs:1245) for Hitachi URR070, IBM DISPSIGN(SEP) and Micro Focus DISPSIGN"SEP".
- 2026-12-31 23:16 internal-designer: design in design/mf-display-numbers.md, hitachi-execution.md, mf-mainframe-dialects.md; rows MDN-080 to 086, HIT-380 to 383, NUM-778 to 781 (branch t1334). Existing rows, tests and guide texts to change with the code: selfcheck/T1291-logs/with-the-code.md.
- 2026-12-31 23:47 java-engineer: code, cases, tests and docs written on t1334 (batch308 joined, 17798b3b8c); the runtime and the crate compile; waiting for a place in the pool.

## Time

- 2026-12-31 22:29 → 2026-12-31 23:16 internal-designer (design; the three tasks T1334, T1336, T1291 together, 47 min)
- 2026-12-31 23:30 → (open) java-engineer (code of T1291, T1334, T1336 in one session from 23:29)

## Result

## Notes for others
- 2026-12-31 22:15 pm: decisions: root (Z) is T1371 (cobc's rule in all ways); T1291 for Hitachi, IBM and Micro Focus; (K), T1336 and T1291 on one branch with three commits; the random tests take new first numbers for each delivery (COBALTITE_SEED), noted in the delivery's it file.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
