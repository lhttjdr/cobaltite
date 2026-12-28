---
id: T0894
title: Audit of finished work - Files of one run: status, declaratives, record lengths, line sequential, keys
short: 补查：文件
after: [T0670]
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0894-audit-files
branch: t0894-audit-files
depends: []
claims: [design/cases/files.tsv, design/files.md, apps/cobaltite-cli/tests/file_cases.rs, apps/cobaltite-cli/tests/file_cases.txt]
size: M
estimate_h: 2
actual_min: 45
finished: 2026-12-29 02:27
commits: [5ba0e10a8]
progress: 100
updated: 2026-12-29 02:27
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: sequential, line sequential, relative and indexed files in one run: each status by each statement, AT END and declaratives, variable records, OPTIONAL, REVERSED, LINAGE, assignment of names. What happens between runs is in design/cases/files-between-runs.tsv.

## Time

- 2026-12-29 01:27 → 2026-12-29 01:34 runtime-engineer (7 min)
- 2026-12-29 01:48 → 2026-12-29 01:59 runtime-engineer (11 min; paused for the hand-back of T0670 and T0675)
- 2026-12-29 02:00 → 2026-12-29 02:27 runtime-engineer (27 min)

## Cases

## Log

- 2026-12-29 01:34 runtime-engineer: pages read, about 200 rows drafted from them (scratchpad t0894/rows.py, b.py), nothing run yet; paused for the returns of T0670 and T0675.
- 2026-12-29 01:59 runtime-engineer: test, programs and table (233 rows) are in the worktree, not committed. First run of all rows: 31 of 230 differed, 5 of these through mistakes of the draft, corrected by the pages. The second run is under way. Left: read it, design/files.md, the defects here, precheck.
- 2026-12-29 02:27 runtime-engineer: committed 5ba0e10a8. precheck against 2dc5767bc ok: rules 31, file_cases 2 passed, 0 failed. The last run before the commit: 241 rows, nothing skipped. The disk of the pool machine was full at 02:11; only my own folders were removed (t-t0670, src-t0670).

## Defects

Each has its program in `apps/cobaltite-cli/tests/file_cases.txt`; the rows are named by id. "All" = run, compiled and Java. By severity.

### Silent wrong result

1. **OPEN of an indexed file whose keys differ gives 00 instead of 39** (all; files-040 place of the key, 041 longer key, 042 an alternate key more).
   - Pages: HRLHLHPDF209 (places and number of the keys must be those the file was made with), HRLHLPDF613U907 (39), HRCDRHCDIR3Z (KEYCHECK is the default).
   - Cause: the file does not hold its keys; keyed.rs (`open`, `keys_differ`) and KeyedFile.java see a conflict only where two records have the same key. The program then reads and writes by a wrong key.
   - docs/dialects/compatibility/execution.md claims it ("Later levels give 39 whatever the file has"); key_check_hrcdrhcdir3z holds only as its data has equal values. NOKEYCHECK (URR055) and URR054 look at the same `keys_differ`, so by reading their refusals are missed too.
   - Also likely: fewer alternate keys, DUPLICATES on one side, SORT USING of such a file.
2. **Java: RECORD VARYING ... DEPENDING ON of indexed and relative files**: READ gives the longest length and spaces, not the length of the record (files-117, 118; HRLHLHPDF40I). Sequential files are right.
3. **Java: READ INTO of an elementary numeric record moves characters**, not the number: 1234.00 for 0123.40, and a wrong value for a signed one (files-063, 234 to 237, every organization; HRLHLHPDFB02, HRLHLHPDFA02). Cause: `set_record` in cobaltite-java/src/files.rs builds a text for INTO. Also likely: RETURN INTO, which goes through the same function.
4. **Java: SAME RECORD AREA**: after READ of a sequential file the record of the other file does not have what was read: spaces (files-228; HRLHLHPDF20A). MOVE (239) and an indexed file (238) are right.
5. **OPEN OUTPUT of a folder, or in a folder which is not there**: not 9/021 and 9/009 (all; files-037, 039; RT021 and RT009 in emrunt, no other code in fhscod, Server Express 2.0). Cause: `not_opened` in runtime files.rs knows only 35, 37 and 30.

### Valid program stopped or refused

6. **Compiled: WRITE of a relative file in sequential access stops with error 163** when the RELATIVE KEY item has no VALUE (files-088, 241; HRLHLHPDFC0E: WRITE sets it). run and Java go on: `number_for_update` of the interpreter does not read it then.
7. **Java: READ INTO of a group record into a numeric item** makes Java code which javac does not take (files-064).
8. **USE ON INPUT, OUTPUT, I-O, EXTEND: every such program is refused**, URR014 (all; files-179 to 184). The page of USE (HRLHLHPDFC0C) does not tell the files, but ANSI X3.23-1985, VII-51, does: those open in the mode or being opened in it. ISO1985.toml has the value with that page.
9. **WRITE ADVANCING of a LINE SEQUENTIAL file** is refused (all; files-210, 211; HRLHLHPDFC0E, format 1 is for record and line sequential files). The end of the last line after AFTER ADVANCING is open (209).
10. Refused, all: OPEN INPUT REVERSED (033, 034; HRLHLHPDFA07), DELETE FILE (051; HRLHLHPDF80C), START WITH SIZE (158; HRLHLHPDFC05), split keys (165), SUPPRESS WHEN ALL (166), ASSIGN TO LINE ADVANCING FILE (219), ASSIGN TO DISK without a name (224, 225; all HRLHLHPDF209). The refusal of a split key adds a second, wrong message: "KEY is only for reading by a key".
11. Java only, refused: WRITE FROM a number to a numeric edited record (109).

### Accepted without a word, though no page settles it

12. files-016 (OPEN EXTEND, NOT OPTIONAL, missing: 35), 028 (CLOSE WITH LOCK, another SELECT of the path: 00), 065 (short last record: 04), 103 (same key in sequence: 21), 107 (record 0: 24), 127 (REWRITE of another length: 44, while HRLHLPDF613U908 has 45). To be searched, then registered or corrected.

## Result

- Table design/cases/files.tsv (241 rows: 196 ok, 33 defect, 12 unsettled), page design/files.md, programs apps/cobaltite-cli/tests/file_cases.txt, test file_cases.rs: every row in run, compiled and Java; output, status, message where the row has one, and files. The ids of table and programs are compared both ways; a defect which holds fails.
- Defects: above, by severity. Nothing was corrected.
- Not covered: check, lint and graph of these programs; Windows; dialects other than MF; versions before Enterprise Developer; files between runs (own tables).
