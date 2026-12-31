---
id: T1258
title: "Java, Micro Focus: a fixed file without ADVANCING, RECORDING MODE F and OCCURS DEPENDING ON: spaces behind a short record where run writes the bytes of the area"
short: "Java：定长文件短记录补空格而非记录区内容"
state: merged
priority: high
size: S
estimate_h: 2
depends: [T1217]
claims: []
batch: 305
branch: t1257-code
worktree: koopa-rs-t1257-code
actual_min: 303
progress: 99
commits: [61760c673, c346b8d95, 06daf8e6e, ee46a2e8d]
updated: 2026-12-31 13:05
---

## Brief

Tried on main's program by T1217: wrong bytes without a word. See the other ways to a short record in a fixed file; writeWhole of CobolFile. Three smaller findings of T1217 by reading are in its log.

## Time

- 2026-12-30 22:47 → 2026-12-31 00:14 java-engineer (87 min)
- 2026-12-31 01:32 → 02:37 java-engineer (65 min)
- 2026-12-31 02:58 → 04:19 java-engineer (81 min)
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

- 2026-12-31 00:14: test of T1257 with VALUE behind changed to GC+MF only (64545822c); no code change for T1258.
- 2026-12-31 01:32: resumed on i-0bdd70cc7698a390e: file_cases 38 ok of 65 selected FILES-1300..1323 cases (FILES-1322a MF, 1323a IBM, 1323b ISO 1985 passed; other file_cases tests pass; one a_read_only_file_system test skipped: no unshare permission on the machine); hitachi 9, runtime 301+2+7, starting_values 9, files_and_calls short record 1 all ok; log selfcheck/T1258-logs/tests.log. Controls MUT=10..14 red except MUT=12 (is_text) green, noted in T1258-code.tsv. Precheck running.

- 2026-12-31 03:46: code review round 2 returned (cause: a guard and its guide sentence need a case and a control that turns red). Fixed in 06daf8e6e: FILES-1324 (MF FD without clause, AFTER ADVANCING 1 LINE is Print, record alone \nAA\n), row in files.tsv; guide first and Not affected sentences name ADVANCING/printer files (en/zh/ja) and top row; design/files.md; MUT=12 red by FILES-1324; matrix full columns; pool.sh FIL 1300..1324 and cases-by-run 121; cause line. Tests green with T1257 (tests.log); file_cases 38 ok of 66 selected cases incl. FILES-1324a. Precheck log updated (base 64545822c): base reds only (Cobol.java:307).

- 2026-12-31 04:09: review round 3 message's minor doubt touched in ee46a2e8d: guide and design name printer files as organization Print (LINAGE, REPORT or WRITE ... ADVANCING); tests on ee46a2e8d green (file_cases 38/66, starting_values 11, shared 1; tests.log); controls 1..18 all red; precheck ee46a2e8d against 06daf8e6e: steps ok, tests only base reds Cobol.java:307.

- 2026-12-31 04:19: unit loop on ee46a2e8d: tests.log green in T1258-logs (file_cases 38 / 66 selected FILES-1300..1324 incl. FILES-1322a/1323a/1323b/1324a, hitachi 9, data/arithmetic guides, runtime 301+2+7, starting_values 11, shared_storage_cases 1, files_and_calls short 1); controls.log copied (MUT 12 red by FILES-1324); precheck-base-reds.log (steps ok, tests only base red Cobol.java:307). Unit submitted.

## Result

Correction after code review round 1 (P18), branch t1257-code on edba63e37:
- c346b8d95: guide (en, zh, ja) "All records have one length" says by dialect: Micro Focus with no clause, `RECORD CONTAINS n`, `RECORDING MODE F`, or a range `RECORD CONTAINS n TO m` (`1 TO 8`); IBM and ISO 1985 with a range make records of several lengths (not affected). Two rows behind FILES-1321: FILES-1322 (MF range fixed, AAxxxxxx) and FILES-1323 (IBM \0\x06\0\0AA, ISO 1985 \0\x02\0\0AA); cases 1322a, 1323a, 1323b in file_cases.txt; design/files.md says rows 1300 to 1323 and the same sentence.
- Tests in the pool (selfcheck/T1258-logs/tests.log = T1257-logs/tests.log, commit 64545822c, i-0bdd70cc7698a390e; base red Cobol.java:307 of T1221 fixed temporarily for the Java tests and reverted before precheck): file_cases 38 tests ok, 65 cases FILES-1300..1323, FILES-1322a/1323a/1323b pass in run, compiled and Java; hitachi 9 cases ok; data_cases guide 1 ok; arithmetic guide 1 ok; runtime 301+2+7 ok; starting_values 9 ok; files_and_calls short record 1 ok. One skip: a_read_only_file_system (no unshare permission).
- Controls MUT=10..14: red except MUT=12 (is_text) green: a line file with a cut has smallest < record.size, so FILES-1312a/b/d pass without it; noted in T1258-code.tsv. controls.log.
- Precheck edba63e37: commit, text, check, clippy, rules ok; results/tests FAILED only by base reds (331 base results, arithmetic ADD CORRESPONDING, 6 file_cases base cases, 1 data_cases base red, Cobol.java:307 T1221, names lib test); none from T1258. Log T1258-logs/precheck-base-reds.log.
- Affected: only translated programs again; docs/using/other-results.md "The end of a short record in Java", who, old and new, what to do. Run and compiled programs unchanged.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
