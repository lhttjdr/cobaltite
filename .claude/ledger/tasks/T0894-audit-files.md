---
id: T0894
title: Audit of finished work - Files of one run: status, declaratives, record lengths, line sequential, keys
short: 补查：文件
after: [T0670]
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0894-audit-files
branch: t0894-audit-files
depends: []
claims: [design/cases/files.tsv, design/files.md, apps/cobaltite-cli/tests/file_cases.rs, apps/cobaltite-cli/tests/file_cases.txt]
size: M
estimate_h: 2
actual_min: 18
progress: 60
updated: 2026-12-29 01:59
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: sequential, line sequential, relative and indexed files in one run: each status by each statement, AT END and declaratives, variable records, OPTIONAL, REVERSED, LINAGE, assignment of names. What happens between runs is in design/cases/files-between-runs.tsv.

## Time

- 2026-12-29 01:27 → 2026-12-29 01:34 runtime-engineer (7 min)
- 2026-12-29 01:48 → 2026-12-29 01:59 runtime-engineer (11 min; paused for the hand-back of T0670 and T0675)
- 2026-12-29 02:00 → (open) runtime-engineer

## Cases

## Log

- 2026-12-29 01:34 runtime-engineer: pages read, about 200 rows drafted from them (scratchpad t0894/rows.py, b.py), nothing run yet; paused for the returns of T0670 and T0675.
- 2026-12-29 01:59 runtime-engineer: test, programs and table (233 rows) are in the worktree, not committed. First run of all rows: 31 of 230 differed, 5 of these through mistakes of the draft, corrected by the pages. The second run is under way. Left: read it, design/files.md, the defects here, precheck.

## Defects

Preliminary, from the first run; the expected results are not reviewed yet. Programs: the rows of `file_cases.txt` in the worktree with these names.

Silent wrong result
1. OPEN of an indexed file with another place or length of the key, or with an alternate key more than it was made with: 00, expected 39 (HRLHLPDF613U907; HRLHLHPDF209: places and number of the keys must be those the file was made with; KEYCHECK is the default). keyed.rs finds a conflict only where the data show one (two records with the same key), as the file does not keep its keys. All three ways. conflict-key-place, conflict-key-length, conflict-alternate-number.
2. Java: RECORD VARYING ... DEPENDING ON of an indexed or relative file: READ gives the longest length instead of that of the record, and spaces behind it. idx-varying, rel-varying (HRLHLHPDF40I).
3. Java: READ INTO of an elementary numeric record moves its characters, not its number: 1234.00 for 0123.40. read-into-numeric (HRLHLHPDFB02, HRLHLHPDFA02).
4. Java: SAME RECORD AREA: the other record does not have what was read. same-record-area (HRLHLHPDF20A).
5. OPEN OUTPUT in a folder which is not there, or of a folder: another status than 9/009 and 9/021 (RT009, RT021 in emrunt; fhscod). open-output-no-folder, open-folder. All three ways.

Valid code stopped or refused
6. Compiled: a sequential WRITE of a relative file stops with error 163 when the RELATIVE KEY item has no number in it yet (no VALUE). run and Java go on. write-relative-24.
7. Java: READ INTO of a group record into a numeric item gives Java code which javac does not take. read-into-group.
8. USE ... ON INPUT, OUTPUT, I-O, EXTEND: every such program is refused (URR014), as the page of USE does not tell the files. ANSI X3.23-1985, VII-51, tells it: those open in that mode or being opened in it; ISO1985.toml already has that value. use-on-*.
9. WRITE ADVANCING of a LINE SEQUENTIAL file (format 1 of HRLHLHPDFC0E is for record and line sequential files). ls-advancing-*.
10. Split keys, SUPPRESS WHEN ALL, START WITH SIZE, DELETE FILE, OPEN INPUT REVERSED, ASSIGN TO DISK, ASSIGN TO LINE ADVANCING FILE (HRLHLHPDF209, HRLHLHPDFC05, HRLHLHPDF80C, HRLHLHPDFA07). Java only: WRITE FROM a number to a numeric edited record.

## Result
