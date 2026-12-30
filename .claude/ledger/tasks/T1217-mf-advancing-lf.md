---
id: T1217
title: "Micro Focus: a plain record sequential file with mixed WRITEs gets x"0A" before a record written without ADVANCING"
short: "Micro Focus：顺序文件混用 WRITE 时多写一个换行字节"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: []
progress: 30
batch: 303
branch: t1217-plain-write
worktree: koopa-rs-t1217-plain-write
updated: 2026-12-30 15:17
---

## Brief

studies/points-web/files-screens.md, item 5 (UFI052): the page has that only for PRINTER, a published run has none. Wrong bytes in files today, without a word and without a point. Table: ORGANIZATION, ASSIGN (PRINTER, disk), ADVANCING BEFORE/AFTER/0/PAGE, mixed order, ADV directive, run, compiled, Java. Beside it UFI042 (LINE SEQUENTIAL, AFTER 1 and AFTER 0; the COBOL for UNIX 5.0 page wins for that version).

## Time

- 2026-12-30 14:20 → 14:48 task-investigator (both tasks in one session)
- 2026-12-30 15:03 → 15:17 task-investigator (record format)
- 2026-12-30 15:58 → 16:15 feasibility-checker: check of the study, then internal-designer
- 2026-12-30 16:23 → 16:48 feasibility-checker as internal-designer, round 2 (both tasks in one session)
- 2026-12-30 16:51 → 16:59 feasibility-checker as internal-designer, round 3 (both tasks)

## Log

- 2026-12-30 14:48: study in studies/T1217.md, 275 lines of table, 18 points; the page decides: a WRITE without the phrase advances only to a list device; one value in MF-run.toml, tried with a rule file; UFI052 must go in the same batch (Java). Hand-over: decisions D1 to D5 of the study.
- 2026-12-30 15:02: feasibility-checker: study returned; record format is missing in the table (records of several lengths, mode V, VARYING), D6 for the PM; section 9 of the study.
- 2026-12-30 15:17: study extended by the record format: section 3a, D6, D7 (new, for the PM), 126 new lines of table (398 in all; run = compiled = Java in each), points P21 to P25. Submitted again.
- PM 2026-12-30 15:19, D7: slices 1, 2 keep the length of a short record written with the phrase; slice 3 (web search of published output first) then follows HRLHLHPDFC0E, the entire record area.
- 2026-12-30 16:15: study passed; design of slices 1 and 2 handed in, 71b3d8406 in t1217-plain-write: design/files.md, 38 rows FILES-1170 to 1209, FILES-422 and 424 now for variable format; programs with expected bytes in selfcheck/T1217-programs.txt; docs tests green. UFI052 stays for variable format.
- PM 2026-12-30: tell the user before the merge: Micro Focus reports which mix WRITE with and without the phrase change their bytes.
- 2026-12-30 16:48: design round 2 handed in: missing dimensions "makers of variable format" and "ASSIGN"; narrow rule; 60 rows; 7b5834ab6; docs tests green.
- 2026-12-30 16:59: design round 3: /dev/, LPT1 by either name, RECMODE alone (FILES-1230 to 1233), cells of 17 kinds x 5 orders from a run; 9aa8d6cf1; docs tests green.
- 2026-12-30 17:07: P34 (rows compared with their programs) and the web search in docs/evidence/micro-focus.md; ba452c219; docs tests green. Design finished, for the coder.
