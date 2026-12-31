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
- 2026-12-31 23:18 internal-designer: ff1c117c07: design in design/copy-replace.md (two sections), rows RPL-059 to 089, CPR-091, PCS-020 to 024; one rule: the rest of a line goes back to the source of its stage. Wider than the study: a comment-entry behind REPLACE on one line runs in IBM and GnuCOBOL today only as it is unseen, so REPLACE in a comment-entry is a word of the comment in every dialect; and REPLACE ends with the program in all but GnuCOBOL (cobc) and ISO 2002. docs tests green.
- 2026-12-31 23:38 internal-designer: 1d13c9f7da: round 2, points 1 to 5 of the return, P15, P16; rows RPL-059, 060, 069, 070, 072 changed, RPL-090 to 093 new; Hitachi search recorded.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)
- 2026-12-31 22:24 → 2026-12-31 23:18 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:24 → 2026-12-31 23:38 internal-designer (T1323 and T1331 together)

## Result

## Notes for others
- 2026-12-31 22:15 pm: D1: the task is now: a second REPLACE (or REPLACE OFF) on a line is refused though valid (Micro Focus, IBM, GnuCOBOL), and INCLUDE behind one which was not done is lost. D2: text behind END-EXEC stays as it is.
