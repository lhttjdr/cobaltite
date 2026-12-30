---
id: T1258
title: "Java, Micro Focus: a fixed file without ADVANCING, RECORDING MODE F and OCCURS DEPENDING ON: spaces behind a short record where run writes the bytes of the area"
short: "Java：定长文件短记录补空格而非记录区内容"
state: review
priority: high
size: S
estimate_h: 2
depends: [T1217]
claims: []
batch: 304
branch: t1257-code
worktree: koopa-rs-t1257-code
actual_min: 70
progress: 70
commits: [61760c673]
updated: 2026-12-30 22:47
---

## Brief

Tried on main's program by T1217: wrong bytes without a word. See the other ways to a short record in a fixed file; writeWhole of CobolFile. Three smaller findings of T1217 by reading are in its log.

## Time

- 2026-12-30 22:47 → (open) java-engineer
- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:03 → 2026-12-30 21:13 java-engineer (70 min, code of T1257, then T1258, in one session)

## Log

- 2026-12-30 18:39: study: files.rs:171 does not ask for OCCURS DEPENDING ON. Also without RECORDING MODE F, IBM, ISO 1985, relative, indexed, FROM, REWRITE. Not cured by 303. 1 h, one slice with T1257, after T1217. studies/T1258.md, selfcheck/T1258-points.md, T1258-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/files.md "A record which OCCURS DEPENDING ON makes shorter", FILES-1300 to 1313; programs selfcheck/T1258-programs.txt, results of today selfcheck/T1258-logs. One condition in files.rs:173. For the code: the lines `told` and `control` of selfcheck/T1258-design.tsv.
- 2026-12-30 20:00: round 2: P14 to P17: check_counts before WRITE and REWRITE, behind the MOVE of FROM; FILES-1314 to 1321; 60 programs with the Java changed by hand, valid and invalid counts, as run; study A1 and A2 corrected.
- 2026-12-30 20:44: code, 62 cases, table, design, guide (en, zh, ja) written; commit 61760c673 on those of T1257. Nothing of the new code has run. Here: docs tests ok, precheck commit and text ok, the 62 cases by `run` of the binary of main as they have it (selfcheck/T1258-logs/cases-by-run.log). A test more than the rows: a contained program which writes the record of the file around it.
- 2026-12-30 21:13: compiled in the pool on 61760c673, no warning: runtime, java, cli with their tests (selfcheck/T1257-logs/compile.log). Handed over to the review by reading; no test has run.
- 2026-12-30 21:20: PAUSED, see the log of T1257. P18, nothing changed yet: the guide (en, zh, ja) says by dialect that RECORD CONTAINS 1 TO 8 is one length for Micro Focus and several for IBM and ISO 1985.
  - Two rows behind FILES-1321, ids 1322 and 1323 (free, but not in row-ids.md: the PM). Program of FILES-1302 with `record contains 1 to 8 characters`; run of main (tried): MF `AAxxxxxx`; IBM `\0\x06\0\0AA`; ISO 1985 `\0\x02\0\0AA`.

- 2026-12-30 23:04: correction after code review round 1 in c346b8d95: guide (en, zh, ja) and design/files.md say RECORD CONTAINS n TO m by dialect (MF one length, FILES-1322; IBM and ISO 1985 several lengths, FILES-1323), with 3 new cases; T1257 in fd3a8495b. Pool tests started.

## Result

The run after midnight is that of T1257: selfcheck/T1257-logs/pool.sh tests, controls, precheck (FILES-1300 to 1321 are in file_cases).

Affected: only programs translated to Java again; docs/using/other-results.md, "The end of a short record in Java", who, old and new, what to do.
