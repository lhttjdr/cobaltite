---
id: T1310
title: MF: run panics when methods use a file described in the OBJECT paragraph
short: MF 面向对象：方法使用 OBJECT 段里的文件时崩溃
state: ready-to-merge
batch: 310
priority: high
size: S
estimate_h: 4.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1310
branch: t1310
depends: []
claims: []
progress: 100
sprint: 2027-01-01
---

## Brief

Found by the design review of T1298 (2026-12-31), binary of 12-30: run ends with exit code 101, interp/src/files.rs:131, 'it and those around it were called', when methods use a file described in the OBJECT paragraph; check says nothing. Program: /home/demo/tmp/T1298-r/t5.py, first and third case. Look at compiled and Java too.

## Log

- 2026-12-31 22:01 study written: studies/T1310.md: opclap.htm#s007 gives each object its own file connector; run panics, compiled writes the records of two objects into one file, Java is right; compiled tried with the build of 12-30 only
- 2026-12-31 23:10 feasibility PASS (study section 9): B3 proved, both slices as one delivery; E4 (copy of an object) new; points in selfcheck/T1310-points.md
- 2026-12-31 23:42 internal-designer: design 3b0a45d282 in t1310: each object its own connector in run and compiled, finalize closes, UOO134 for a copy, WITH DATA of a class with a file refused in run and compiled (wrong values today), FILE SECTION refused in IBM paragraphs and class extensions; web search for UOO134 still open; texts of the guide in selfcheck/T1310-logs/with-the-code.md
- 2026-12-31 23:53 internal-designer: design handed in again after the first return, c68c50b48a

- 2027-01-01 00:51 runtime-engineer: code, tests, guide and compatibility written, not committed; FILES-1530 to 1565 ran in the three ways, all as in the table but the words of FILES-1564 (row corrected); CHAIN added (design had not it)
- 2027-01-01 01:18 runtime-engineer: committed 197f6be373; precheck ok against 98d7f1ccc (713 s), handed to the review of the code

- 2027-01-01 02:02 runtime-engineer: return answered, a8a21ca868: USE by file name and mode (FILES-1531b, c), FILE STATUS at "finalize" (1543b), Callback named; no product code

## Time

- 2026-12-31 21:16 → 2026-12-31 22:01 task-investigator (T1309 and T1310 together, 36 min of it waiting for the build of main)
- 2026-12-31 22:03 → 2026-12-31 23:10 feasibility-checker (T1309 and T1310 together, most of it waiting for the build and the pool)
- 2026-12-31 23:08 → 2026-12-31 23:42 internal-designer (T1310 and T1309 together)
- 2026-12-31 23:48 → 2026-12-31 23:53 internal-designer (T1310 and T1309 together)

- 2026-12-31 23:54 → 2027-01-01 00:35 runtime-engineer (T1310 and T1309 together; 41 min, then the usage limit)
- 2027-01-01 00:51 → 2027-01-01 01:39 runtime-engineer (T1310 and T1309 together)

- 2027-01-01 01:50 → 2027-01-01 02:02 runtime-engineer (returns of T1310 and T1309)

## Result

- Commits: 2fadadc092 (evidence, the whole commit dede6cf3b6 of evid-0101, so that it joins without a conflict), 197f6be373, in t1310.
- Done: each object has its own connector (run, compiled; Java had it), "finalize" closes, UOO134, the three refusals.
- Not in the design, added: CHAIN forgets the objects, so it closes their files too (FILES-1553, design/mf-classes.md). Java's Part has decideCopy() in place of openFile(), as Cobol.java cannot name CobolFile. FILES-1564 stops with the words of the file, not of the record. LINAGE of an EXTERNAL file is refused already, so WITH DATA asks for the record area alone.
- Affected: docs/using/other-results.md, six rows and the section files-of-objects (en, zh, ja), its program run by files_of_objects.rs.
- results_of_run: no program of this commit; the 10 changed are told by 9caef815d and daa745487 before it.

## Notes for others
- 2026-12-31 22:26 pm: E1: a file open at finalize is closed (ISO FCD 2001 9.1.4; Micro Focus silent, docs/evidence/README.md#mf-finalize-open-file).
- 2026-12-31 23:08 pm: study passed. E4: a registered point, refused when the copied object has an open file (search first); finalize closes in Java too; slices 1 and 2 together, 4.5 h.
- 2026-12-31 23:43 pm: decision 1: WITH DATA of a class with a file is refused as not yet (wrong values today); the layout comes with T1367. Decision 2: IBM FILE SECTION in FACTORY or OBJECT is refused (Language Reference p. 162), told in the guide.
- 2026-12-31 23:54 pm: UOO134: the search is done (evid-0101, #mf-copy-of-object-with-open-file): no page settles it; the point may be registered, refused by default.
