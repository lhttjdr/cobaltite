---
id: T1300
title: RM/COBOL: debugging lines before OBJECT-COMPUTER are comments
short: RM/COBOL：OBJECT-COMPUTER 段之前的调试行按注释处理
state: todo
priority: medium
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: [T1213]
claims: []
progress: 0
---

## Brief

Cut from T1213 (4 design rounds, 2026-12-31). RM/COBOL 12 LR pp. 31-32, 48, 53, 61. Text, rows and programs of the design: branch t1213-debugging f2973bd6c, selfcheck/T1213-points.md P33 to P39, /home/demo/.cobaltite/scratch-moved/T1213/review4 (ordrep, ordcopy, special, order, taken, nested). First question of the study: parse a second time only where the tree shows a misread line, with the lines decided from the tree; that may answer W2 to W5 at once.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 pm: material of the design: selfcheck/T1300-rows.tsv, T1300-programs.txt, T1300-guide.md, T1300-logs/. Silent wrong result on main to correct here: `D REPLACE` between the clause and OBJECT-COMPUTER is carried out.
