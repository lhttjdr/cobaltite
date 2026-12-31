---
id: T1323
title: "A second REPLACE on one line is refused though valid; INCLUDE behind one not done is lost"
short: "同一行第二个 REPLACE 被误拒"
state: doing
priority: high
size: S
estimate_h: 1.5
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

- 2026-12-31 22:15 task-investigator: study in studies/T1323.md. The brief is refuted: two INCLUDE on one line are both done; SAMEL of T1306 ran past column 72. Real defects of the same root: REPLACE behind REPLACE on a line is refused (MF, IBM, GC), INCLUDE behind one which was not done is lost. Size S, 1 h.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)

## Result

## Notes for others
- 2026-12-31 22:15 pm: D1: the task is now: a second REPLACE (or REPLACE OFF) on a line is refused though valid (Micro Focus, IBM, GnuCOBOL), and INCLUDE behind one which was not done is lost. D2: text behind END-EXEC stays as it is.
