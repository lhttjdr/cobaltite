---
id: T1390
title: "Micro Focus: PROCEDURE DIVISION behind PROGRAM-ID (or REPLACE behind AUTHOR) on one line: the program runs, does nothing and says nothing"
short: "Micro Focus：PROCEDURE DIVISION 与 PROGRAM-ID 写在同一行时整段程序悄悄不执行"
state: doing
owner: task-investigator
worktree: koopa-rs-t1390
branch: t1390
priority: high
size: S
estimate_h: 2
depends: [T1323]
claims: [crates/cobaltite-cobol/, crates/cobaltite-semantics/]
---

## Brief

- `PROGRAM-ID. A. PROCEDURE DIVISION.` on one line: `run` shows nothing, status 0, no message (Micro Focus). IBM and GnuCOBOL refuse it here with "A has no PROCEDURE DIVISION"; cobc 3.2 runs it. The same behind a REPLACE which follows `AUTHOR. ME.`. Found by the code review of T1323; older than it.
- Wanted: by the page (area A, what may stand on a line in Micro Focus fixed and free format) it runs or is refused; never silent. Ask the same for the other division and section headers and the other dialects (GnuCOBOL runs it by measurement).

## Log

## Time

## Result

## Notes for others
