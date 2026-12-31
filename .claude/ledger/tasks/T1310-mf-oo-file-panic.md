---
id: T1310
title: MF: run panics when methods use a file described in the OBJECT paragraph
short: MF 面向对象：方法使用 OBJECT 段里的文件时崩溃
state: doing
priority: high
size: S
estimate_h: 4.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1309
branch: t1309
depends: []
claims: []
progress: 0
---

## Brief

Found by the design review of T1298 (2026-12-31), binary of 12-30: run ends with exit code 101, interp/src/files.rs:131, 'it and those around it were called', when methods use a file described in the OBJECT paragraph; check says nothing. Program: /home/demo/tmp/T1298-r/t5.py, first and third case. Look at compiled and Java too.

## Log

- 2026-12-31 22:01 study written: studies/T1310.md: opclap.htm#s007 gives each object its own file connector; run panics, compiled writes the records of two objects into one file, Java is right; compiled tried with the build of 12-30 only
- 2026-12-31 23:10 feasibility PASS (study section 9): B3 proved, both slices as one delivery; E4 (copy of an object) new; points in selfcheck/T1310-points.md

## Time

- 2026-12-31 21:16 → 2026-12-31 22:01 task-investigator (T1309 and T1310 together, 36 min of it waiting for the build of main)
- 2026-12-31 22:03 → 2026-12-31 23:10 feasibility-checker (T1309 and T1310 together, most of it waiting for the build and the pool)

## Result

## Notes for others
- 2026-12-31 22:26 pm: E1: a file open at finalize is closed (ISO FCD 2001 9.1.4; Micro Focus silent, docs/evidence/README.md#mf-finalize-open-file).
- 2026-12-31 23:08 pm: study passed. E4: a registered point, refused when the copied object has an open file (search first); finalize closes in Java too; slices 1 and 2 together, 4.5 h.
