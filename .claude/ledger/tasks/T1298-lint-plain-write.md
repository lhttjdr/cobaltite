---
id: T1298
title: Lint (MF): WRITE without ADVANCING beside WRITE ... ADVANCING
short: 提醒：MF 报表中不带 ADVANCING 的 WRITE 会连成一行
state: todo
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: [T1217]
claims: []
progress: 0
---

## Brief

Proposed by the code review of T1217 (2026-12-31): the bytes of such files change without a message. A lint rule of group FIL, Micro Focus, default warning, at each WRITE without the phrase where the file has fixed format, is no printer, and also has a WRITE with the phrase. The text names the remedy: AFTER ADVANCING 1 LINE, or LINE ADVANCING FILE (docs/using/files.md). Same window as T1217. Pages: HRLHLHPDFC0E, system-reference-2-54.

## Log

## Time

## Result

## Notes for others
