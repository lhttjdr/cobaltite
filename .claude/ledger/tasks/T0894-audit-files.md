---
id: T0894
title: Audit of finished work - Files of one run: status, declaratives, record lengths, line sequential, keys
short: 补查：文件
after: [T0670]
state: ready-to-merge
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

## Review 1 (RETURN)

T0894 review of 5ba0e10a8: **RETURN**. By reading only, nothing run, nothing changed. Not every ok row was opened.
T0920 can start: the expected results of 2, 3, 4, 7 and 11 are right, but take A1 to A5 with it. IDs are ED 2.1 en unless named.

**A. Touches T0920 (Java: 2, 3, 4, 7, 11)**
1. **063, 234-237 (defect 3): right only for a fixed record with IOCONV**, the default (HRCDRHCDIR3U; no row cites it). "Make Java do what run does" would go too far in these cases, none of which has a row:
   - RECORD VARYING: RETURN INTO is a group move (HRLHLHPDFB04, also ED 11.0). For READ INTO, X3.23-1985 READ GR 8b (VII-45) says the same; HRLHLHPDFB02 is silent.
   - NOIOCONV: READ INTO and WRITE FROM are group moves, RETURN INTO is not covered by it.
   - By reading, `run` itself makes a numeric move for VARYING: ir/src/files.rs:121 sets `length_read` only where the rest is not spaces, and MF has `rest-of-area = "spaces"`. So check run and compiled too.
2. **117 (defect 2): split it.** The READ lengths are right (HRLHLHPDF40I). The REWRITE from 4 to 5 giving 00 has no page in the row, and HRLHLPDF613U908 has 45 "(all files)" for another size. For 00: HRLHLHPDFB05 asks for equal length only in formats 1 and 2, and X3.23-1985 IX, REWRITE GR 12 only for a length within VARYING. Give it its own row with the conflict named.
3. **118 (defect 2): expectation right, source wrong.** fhorgs says "relative files always contain fixed-length records". Cite fhfile 14.3.4 (SE 2.0): the record header holds the logical length.
4. **109 (defect 11): right, but the row is `ok` though Java refuses it.** `every_row_has_its_program` makes a `no` a defect only when `run` is `no`. So there are 34 defects, not 33. REWRITE FROM and RELEASE FROM of a number have no row.
5. **228 and 064 (defects 4, 7): right.** Missing for 4: relative and line sequential files, READ INTO, REWRITE, records of two lengths.

**B. Defects 1, 5, 6, 8, 9**
6. **040-042 (defect 1): 39 is right for ED/VC 2.1 to 11.0** (HRCDRHCDIR3Z). The rows name no edition, and older pages differ:
   - The KEYCHECK directive in Object COBOL 4.1, OCDS 4.2, SE 1.0 and SE 2.0 (cyadir) checks only the *number* of keys: that supports 042, not 040 and 041. SE 2.0.11 SP1 has today's text.
   - The file handler option KEYCHECK=ON in SE 2.0 (fhcnfg) wants every definition to match. SE 1.0 fhcnfg has the ON and OFF texts swapped.
   - COBOL 3.2: `isam_open_key_check`, already in execution.md.
7. **NOKEYCHECK needs rows by edition.** SE 2.0 fhcnfg and SE 4.0 SP2 mgfile: keys that are named must still be in the file (SE 2.0: else 3/9). ED, and SE 4.0 SP2 classic fhcnfg: OPEN succeeds, and I/O which names a wrong key gives 3/9.
8. **"DUPLICATES on one side" (likely, under defect 1) has no page.** HRLHLHPDF209 names description, place and number only. T0894 also does not say what OPEN does with a file that holds no key information (made before the correction).
9. **037 (defect 5): right for VC/ED 6.0 to 11.0 only**, where COBRT021 is "recoverable" (toc, HRERRHRERR0N). The cited SE 2.0 emrunt calls 021 *Fatal*, and 4.2.3 ends the program on fatal errors. Name the edition. 039 is right (009 is recoverable in both). Missing: OPEN INPUT, I-O and EXTEND in a folder which is not there.
10. **088, 241 (6), 179-184 (8; VII-51 confirmed), 210, 211 (9): right.**

**C. Defects 10 and 12, unsettled rows**
11. **Defect 10: right** (033, 034, 051, 158, 165, 166, 219, 224, 225).
12. **065 is settled, not "no page tells".** RT018: "A part record has been found at the end of a file ... reports this error (Recoverable)" (emrunt SE 2.0, SE 4.0 SP2; COBRT018 in VC 8.0 and 11.0 toc). fhfsta: the extended code is returned if it is more specific. Expect 9/018, a defect if run gives 04 as T0894 says.
13. **205: "the rest comes with the next READ" is not in fhorgs**, in any edition here. Remove the claim.
14. **016 stays unsettled**, but add the OPEN rule for EXTEND, "If the file does not exist it is created" (HRLHLHPDFA07), against 35 in U907.
15. **127 stays unsettled**: U908 has 45, the table U910 leaves 45 empty, fhscod has 44. 028, 038, 069, 094, 103, 107, 207, 209: agreed.

**D. ok rows without support**
16. **214, 215**: the cited HRLHLHPDF40I says RECORD VARYING does *not* affect line sequential files, yet both rows expect an effect. Make them unsettled.
17. **223**: the upper case of `NMFILE` is our own choice; execution.md:1163-1165 says no page tells the case for `dd_`. Unsettled, or a registered point.

**E. Cases a user meets, no row**
18. **REWRITE of a line sequential record by a shorter one**: HRLHLHPDFB05 (format 1) and U908 call it successful; the product stops (`SHORTER_LINE`). A valid program is stopped, so probably high. Only the bytes left in the line are unknown. design/files.md lists it as "not known".
19. **REWRITE by a longer line**: the product gives 44 (`rewrite_line_of_micro_focus`, runtime files.rs); U908 describes line sequential under 45. Same conflict as 127.
20. Also none: ACCESS RANDOM, NOOPTIONAL-FILE, NOANS85 statuses, a write-protected file, `dd_` mapping, RETURN INTO.

**F. Table and tests**
21. **No row names its edition, and IDs move**: HRLHLHPDFB02 is READ in ED 2.1 en and 6.0 to 11.0, but RAISE in ED 3.0 to 5.0 ja; HRLHLHPDFB05 is REWRITE or RETURN; HRLHLHPDFC0E is XML PARSE in ED 2.1 ja and 2.2 ja. One line in design/files.md naming the edition would do.
22. **Narrow tests**: 192 accepts any failure and checks no message; 188 looks only for "f.dat". `any` rows do not compare files between the three ways.

**For cases.md**
- A row is `ok` only if no way refuses it; `no` in Java alone is a defect too.
- A conversion rule (INTO, FROM): fixed and VARYING records, the directive that turns it off, and RETURN/RELEASE, each from its own page.
- "No page tells" for a status: also read the run-time error list (emrunt, COBRTnnn) and whether the error is fatal or recoverable in that edition.
- A row that shows several results: each one needs its own page, or it is split.

Needs: PM to pass A to T0920, make tasks for 18 and 12, and send B to F back to T0894.
