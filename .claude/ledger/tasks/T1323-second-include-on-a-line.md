---
id: T1323
title: A second EXEC SQL INCLUDE on one line is not done and the file does not parse
short: 同一行第二个 EXEC SQL INCLUDE 不被处理
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1323
branch: t1323
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the design of T1306. Pro*COBOL and OpenESQL: two EXEC SQL INCLUDE ... END-EXEC on one line: the second is not done and the file does not parse. Search the page first (may two statements stand on a line).

## Log

## Time

- 2026-12-31 21:17 → (open) task-investigator (both tasks together)

## Result

## Notes for others
