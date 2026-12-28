---
id: T0915
title: Micro Focus - size error with NOTRUNC, COMP-X to PIC X, comparison of binary and packed items with text, 38 digits
short: MF 数值错误结果和比较
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0915-mf-numeric
branch: t0915-mf-numeric
depends: [T0891]
claims: []
size: M
estimate_h: 5
progress: 0
started: 2026-12-29 02:21
updated: 2026-12-29 02:21
---

## Brief
Defects of the audit T0891, by number in its task file ("Defects", with pages and places in the code); rows in design/cases/move-arithmetic.tsv. Defects 1, 2, 3, 8 and 10. 3 also in EVALUATE, SEARCH, PERFORM UNTIL and level 88. 8 also in a release build: is the result silently wrong there?
Every corrected row changes from `defect` to `ok`, in run, compiled programs and Java, with neighbour rows. Other dialects share the code: Micro Focus only, unless their manuals say the same.

## Cases

## Time
- 2026-12-29 02:21 → (open) runtime-engineer

## Log
- 2026-12-29 02:21 runtime-engineer: started; reading the code places of defects 1, 2, 3, 8, 10.

## Result
