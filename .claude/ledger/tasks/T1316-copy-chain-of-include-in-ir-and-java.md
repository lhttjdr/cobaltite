---
id: T1316
title: Java refuses a program which includes the same member twice; wrong or empty copy of INCLUDE text in run --json
short: Java：同一成员 INCLUDE 两次被误拒；run 的位置缺 copy
state: doing
priority: high
size: S
estimate_h: 1.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1306
branch: t1306
depends: []
claims: []
progress: 0
batch: -
---

## Brief

studies/T1306.md section 9 (A8): with a member with a statement taken in twice by EXEC SQL INCLUDE, cobaltite java refuses a valid program ('two statements at the same place of the source'), run prints both; run --json gives an empty or wrong copy for text of an INCLUDE, against docs/using/json.md; compiled not tried. One shared function for the chain of copies, with slice 1 of T1306 (graph).

## Log

## Time

## Result

## Notes for others
