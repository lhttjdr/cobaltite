---
id: T0920
title: Java - files: RECORD VARYING, READ INTO of numbers and groups, SAME RECORD AREA, WRITE FROM a number
short: Java 文件读写错误结果
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0920-java-files
branch: t0920-java-files
depends: [T0894]
claims: [cobaltite-java files.rs, keyed.rs, texts.rs, the record format of KeyedFile.java (not locks or side files), got_record of cobaltite-ir files.rs, options.md and java.md (three languages), file_cases.rs/.txt, design/cases/files.tsv, design/files.md, docs/using/java-files.md, semantic-rules.md (three languages), cobaltite-runtime keyed.rs, cobaltite-rules rule files + run.rs + probe + options_dump/hashes.tsv]
size: M
estimate_h: 4
progress: 100
commits: [957e6e047, b575b6a31, c0984bdfb, e195c1028, 8d9ca8c77]
actual_min: 132
started: 2026-12-29 02:28
updated: 2026-12-29 04:46
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defects 2, 3, 4, 7 and 11; RETURN INTO as well.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

Expected results from the pages of T0894 (HRLHLHPDFB02 READ INTO is a MOVE; HRLHLHPDFB04 RETURN INTO; HRLHLHPDFA02 MOVE; HRLHLHPDF40I; HRLHLHPDF20A; HRLHLHPDFC0E). Each a row of design/cases/files.tsv, three ways.

| # | Case | Expected |
| --- | --- | --- |
| 1 | READ INTO of a number: zoned, decimals, signed, SIGN SEPARATE, COMP-3, COMP; sequential, line sequential, relative, indexed, READ KEY | as MOVE record TO item |
| 2 | target numeric edited, alphanumeric, JUSTIFIED, COMP-3, group, subscripted | as MOVE |
| 3 | record edited (numeric, alphanumeric), JUSTIFIED, group; used only by READ INTO or WRITE FROM ("passing"), and used elsewhere too | the same in both |
| 4 | group record into a numeric item, zoned, COMP-3, signed: bytes as they are | group move |
| 5 | record with OCCURS DEPENDING ON; RECORD VARYING without DEPENDING ON, READ INTO | only as long as the record |
| 6 | RETURN INTO of 1, 2 and 4 | the same |
| 7 | WRITE, REWRITE, RELEASE FROM number to edited, edited, JUSTIFIED, number record | as MOVE, then the statement |
| 8 | RECORD VARYING, and records of several lengths without the clause: indexed, relative; READ NEXT, KEY, PREVIOUS, REWRITE longer and shorter, closed and opened again; alternate keys | length of the record |
| 9 | the file of 8 written by run and read by Java, and the other way; records of 4095 bytes and more | the same bytes |
| 10 | SAME RECORD AREA: READ of a file whose record is not named; records of other lengths; READ INTO and WRITE FROM with it; three files | what was read is in all |

## Time

- 2026-12-29 02:28 → 2026-12-29 04:15 runtime-engineer (107 min)

- 2026-12-29 04:20 → 2026-12-29 04:34 runtime-engineer (14 min, points of the review)

## Log

- 2026-12-29 02:29 runtime-engineer: case table stands. Causes: READ INTO uses the characters read, not the item (set_record, files.rs); records which only FROM or INTO name are kept as text, edited ones too (find_passing_records); a file whose own records are not named does not fill the shared area (find_files); KeyedFile.java does not know the records of Micro Focus with headers, so an indexed file with records of several lengths has another format on the disk than that of run.
- 2026-12-29 02:42 runtime-engineer: code and rows of defects 2, 3, 4, 7, 11 written. First run (258 rows, before the review): every row which was wrong in Java holds; 4 rows differed: three because the test compiled the Java runtime without CobolSort, one because my program was wrong. Both corrected since.
- 2026-12-29 02:42 runtime-engineer: review of T0894 taken in. A1 holds: run made a numeric move for RECORD VARYING and stopped with error 163 (READ INTO and RETURN INTO), also for line sequential files with the clause. Corrected in got_record (cobaltite-ir), so for the three ways. Not built or tested yet: the pool machine went down.
- 2026-12-29 02:42 runtime-engineer: two states kept for two commits, in scratchpad/t0920/genA (part A, 277 rows) and gen (with B to F, 295 rows). The test now compares the files which the three ways leave, in every row.

- 2026-12-29 03:10 runtime-engineer: machine i-0cd464944c086fd77; batch 291 (0f9732ca3) merged in; first run of file_cases with 295 rows.
- 2026-12-29 03:16 runtime-engineer: file_cases with 295 rows: 294 hold, also with the files compared byte for byte. One differs: OPEN I-O of a sequential file which may only be read is 30 in Java, 37 in run; corrected, with rows for EXTEND and the other organizations. Older Java files with records of several lengths: status 39 and a warning which names docs/using/java-files.md (new page, en/zh/ja, its example is tested), in the three ways. The SORT refusal stays: for T0922.

- 2026-12-29 03:43 runtime-engineer: committed 957e6e047 (part A, 280 rows green) and b575b6a31 (part B, 302 rows green). Related tests: cobaltite-java, -runtime, -ir whole, 11 test files of -interp, two_runs, compile: 1 failure, close_puts_changes_beside_a_file…, the known one of T0875 (left `.cobaltite-writes`); it passed 6 times alone and in a second run of its file (137 of 137).

- 2026-12-29 04:15 runtime-engineer: precheck of b575b6a31 refused is_micro_focus in got_record: made the rule files.into-with-varying. So IBM and ISO change too (they moved a number): group move, by Enterprise COBOL 4.2/6.5 READ and RETURN, X3.23-1985 VII-45. GnuCOBOL measured (PROBE64, eight -std). Commit c0984bdfb, 312 rows; precheck against 73d610024 ok; NIST SQ, IX, RL, ST as in the tables for GC, IBM, ISO. Folders on the machine removed.

- 2026-12-29 04:32 runtime-engineer: points 1 to 3 of review 1 in e195c1028. (1) docs/using/read-into.md, three languages, its example tested for IBM, ISO:1985 and MF with and without the rule file; rows files-313 to 320. (2) design/files.md corrected; defect rows files-321, files-322 (IBM, T0948). (3) java-files.md: all keys; the program now reads by the alternate key, so that records with the same value keep their order. Tested with one, two (order table) and no alternate keys, in the three ways; old relative files files-323. The order table is only written with two alternate keys whose orders contradict, not with one. file_cases 4/4 (323 rows).

- 2026-12-29 04:46 runtime-engineer: the four corrections of the follow-up look in 8d9ca8c77, with rows files-324 to 335 (group record, two descriptions, group into JUSTIFIED; IBM, ISO, MF, GC). file_cases 4/4 (335 rows), guide_versions 3/3; precheck --no-tests ok.

## Result

- **Java**: READ INTO, RETURN INTO, WRITE, REWRITE and RELEASE FROM follow MOVE; indexed files with records of several lengths have the bytes of run; SAME RECORD AREA is filled whichever record is named; OPEN I-O of a sequential file which may only be read is 37, not 30.
- **run, compiled, Java**: INTO of a Micro Focus file with RECORD VARYING is a group move; it stopped with error 163. Not for line sequential files.
- **Older Java files** (records of the longest length, no header): 39 and a warning which names docs/using/java-files.md, in the three ways. Not read: the lengths are lost. The page has a program to convert them, which a test runs.
- **file_cases** compares the bytes of the files of the three ways in every row.
- New defects, only rows: OPEN I-O of an indexed or relative file which may only be read gives 00 (files-301, files-302); READ by a key which is not in the file with NOKEYCHECK gives 00, not 39 (files-285); OPEN I-O and EXTEND in a folder which is not there give 30, not 9/009 (files-282, files-283); Java refuses a SORT file whose RECORD clause is longer than its records (files-264).
- **Rule files.into-with-varying**: group for IBM and ISO, group-except-lines for Micro Focus, move for GnuCOBOL.
- New GC defect, only a row (files-312): cobc takes the record of every file as characters in READ INTO and RETURN INTO; ours keeps the decimals of a numeric record without RECORD VARYING.

## Added by the PM (for the resume)

- The two states for the commits are saved in ~/.cobaltite/patches/batch292/t0920/ (genA, gen).
- Files with records of several lengths written by Java before: they must not be read wrongly. They are recognised and refused with a message that names the remedy (test), and the docs say it; reading both formats is better if it is small.
- SORT file whose RECORD clause is longer than its records, refused by Java (row return-into-varying): take it in if small, else name it for T0922.

## Review 1 (RETURN)

T0920 review 1 of 957e6e047, b575b6a31, c0984bdfb: **RETURN**. Three points, all docs or table; I found no defect in the changed code. By reading, plus small programs on the older debug binary in the main checkout. The branch itself was not built or run.
1. **Changed results are not told** (crates/cobaltite-ir/src/files.rs:1312-1325). With `RECORD VARYING FROM 2 TO 4`, `READ INTO` a PIC 9(8) from an elementary 9(4) or X(4) record holding 1234 gives 00001234 today in IBM, ISO:1985 and MF, with no error. The branch makes it a group move: "1234" and 4 spaces. The Result names only error 163 for MF; that came where the clause is longer than the record.
   Only semantic-rules.md:711 and options.md:169 state the rule. docs/using must say, in en, zh and ja: who is affected, old and new result, and `into-with-varying = "move"` as the way back, with a tested example. Add rows for an X(n) record and for a clause no longer than the record.
2. **design/files.md, "`INTO` and `FROM` are a `MOVE`", is wrong for IBM, and no row shows it.** Without the clause, IBM takes the record as characters (`length_read` branch, files.rs:1291, unchanged here). 9(3)V9 with 12.3 gives 123.00 in an edited item; S9(3)V9 COMP-3 stops with "not a valid number". READ in 4.2 and 6.5 asks for the MOVE rules. ISO:1985 and MF are right. Correct the sentence and add a `defect` row; the code can be its own task.
3. **The conversion in docs/using/java-files.md fails for some affected files.** If alternate keys with duplicates have no common order, the old file starts with an order table (the form of files-279). The page's program describes only the primary key: on such a hand-made file it stops with 39, no warning and no new.dat. The page (3 languages) must say that `old-file` needs all alternate keys too, and a test must convert such a file. Today's test covers one hand-made file without alternate keys, only with `run`.
**Checked, right:** the group-move sentence is in Enterprise COBOL 4.1, 4.2, 6.1-6.5, X3.23-1985 (READ and RETURN) and HRLHLHPDFB04; HRLHLHPDF40I supports the exception for lines. HRLHLHPDFB02 is silent on READ, and the rule file says so.
**Files:** the headed format matches between Rust and Java by reading; the test compares the files left in every row, except ways marked `no` or `wrong`. Old indexed Java files get 39 with the warning; I found no way to read one wrongly in silence. Old relative files give the longest length: the page says it, no test does. Points A to F are met; docs match in 3 languages apart from the above.
**Later:** (a) IBM, several descriptions not all alphanumeric, variable length, no VARYING: the pages ask for a group move, today 00001234. (b) Run the conversion compiled and in Java. (c) A row for old relative files. (d) `contains("VARYING")` (files.rs:1313, same idiom at 389) would also match a constant named so; not tried.
**For cases.md:** "A changed rule: run the old binary on each dialect and record kind, and list old and new results"; "A conversion program in the docs: try it on every form of the old file (alternate keys, order table, empty)".

## Review 2 (RETURN)

T0920 follow-up, c0984bdfb..e195c1028: **RETURN**, for one wrong statement in the new page. Points 2 and 3 are closed; point 1 is closed except for that. Old results below come from the older main debug binary; new ones are read from the code (`got_record` makes both sides a group). The branch was not run.
1. **docs/using/read-into.md, "Who is affected", third bullet (en, zh, ja).** "The record is one elementary item" and "Nothing changes if one of the two is a group" are false:
   - Group record `01 r. 03 r1 pic x(4).`, VARYING 2 TO 4, INTO a PIC 9(8): IBM and ISO:1985 gave 00001234; now "1234" and 4 spaces. INTO `zzzz9.99` gave 1234.00, INTO a JUSTIFIED item was right-justified. MF did not change for the first two.
   - Two record descriptions (both PIC X, or both groups), INTO a PIC 9(8): 00001234 in IBM, ISO:1985 and MF; now a group move.
   - Correct: affected when the item after `INTO` is elementary and numeric, edited or JUSTIFIED, whatever the record is, or when the record is numeric or edited and the item is not a group. Add rows for a group record and for two descriptions. Also say that MF stopped with error 163 where the clause is longer than the record.
2. **Small, same commit: design/files.md contradicts itself on GnuCOBOL.** The "`INTO` and `FROM`" item says GnuCOBOL takes the record as characters. Known limits and files-312 say cobc does so, but ours keeps the decimals without the clause.
3. **Small, java-files.md step 2:** "without one of them `OPEN` gives 39" holds only if the file starts with the order table. Without it, leaving out the alternate key opened and converted the file. Write "can give 39".
**Pages cited in read-into.md:** Enterprise COBOL 4.2 and 6.5, X3.23-1985 and HRLHLHPDFB04 carry the rule. HRLHLHPDFB04 is RETURN only; say that `READ` for MF rests on X3.23-1985, as the rule file does.
**Conversion program:** right. Reading by `old-name` and writing in that order keeps its duplicates in order. The limit with several such keys is told in all three languages. The test covers one key, two keys with the order table, no alternate key and a left-out key, in run, compiled and Java.
These are corrections of text and rows; I need no third review if the PM checks the bullet against the cases above. **Separately:** IBM without the clause (files-321, 322), and IBM with several descriptions of variable length.
