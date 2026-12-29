---
id: T0598
title: "RM status codes, locks and clauses under DIALECT\"RM\" (R5, split b)"
short: RM 状态码和锁
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.4
actual_min: 0
progress: 20
state: running
worktree: ../koopa-rs-t0598-rm
branch: t0598-t0694-rm
depends: T0693 T0672
claims:
---

## Brief

RM status codes (BKCGCGRMSCS003), LOCK MODE AUTOMATIC/RETRYLOCK, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND; RM file formats are not described: refuse FILETYPE"21". Split before dispatch. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

- 2026-12-29 12:00 → 12:08 runtime-engineer: pages, programs tried with the binary of main, case table (with T0694)

## Log

- 2026-12-26 17:26 pm: narrowed to split b of T0687: status codes (BKCGCGRMSCS003), locks, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND. The formats are T0693 to T0696.

- 2026-12-26 17:15 pm: order by the user: after T0688 to T0691 and T0692; T0598 also waits for T0687 (file formats).

- 2026-12-26 pm: created from T0592's split.

## Cases

12:08, before the code, for T0598 and T0694. Every row for run, compiled programs and Java, but 848, 849 and 851, which no run reaches while DIALECT"RM" is refused (tests by the errors told and by `check`). "Today" is by reading b294-fix-rest and by trying some of the programs with the older binary of main (no FILE STATUS with 21; RECORD DELIMITER, NO REWIND, INTEROP, CODE-SET).

| Row | Case | Expected | Page | main or batch 294 today |
| --- | --- | --- | --- | --- |
| FILES-830 | FILETYPE"21" and FILE STATUS, OPEN INPUT of a file which is not there | 35 | BKCGCGRMSCS003 (9/013) | refused |
| FILES-831 | the same, file without permission | 37 | BKCGCGRMSCS003 (9/035, 9/037) | refused |
| FILES-832 | the same, OPEN after CLOSE WITH LOCK | 38 | BKCGCGRMSCS003 (9/138, 9/210) | refused |
| FILES-833 | the same, OPEN twice; CLOSE of a closed file | 41; 42 | BKCGCGRMSCS003 (9/141, 9/142) | refused |
| FILES-834 | the same, REWRITE without READ; READ after the end; READ, WRITE, REWRITE in the wrong mode | 43; 46; 47, 48, 49 | BKCGCGRMSCS003 (9/143, 146 to 149) | refused |
| FILES-835 | the same, OPEN of an indexed file by another key or record length (39 without the directive) | 98 | BKCGCGRMSCS003 (9/139); fhscod (Server Express 2.0): 39/44 is RT139 | refused |
| FILES-836 | the same, WRITE or REWRITE of a wrong length (44 without the directive) | 98 | as 835 | refused |
| FILES-837 | the same, OPEN of a file which another one has locked | 93, two characters | BKCGCGRMSCS003 (9/065) | refused |
| FILES-838 | the same, READ, REWRITE, DELETE of a locked record | 99, two characters | BKCGCGRMSCS003 (9/068) | refused |
| FILES-839 | the same, statuses which are not in the table and have two digits: 0x, 1x, 2x, 30, 34 | as without the directive (our reading: the table lists only what differs or is 9/nnn) | not told by the page | refused |
| FILES-840 | the same, 9/007 (disk full), 9/041 (corrupt index), 9/042 (broken pipe) | OPEN QUESTION 1 | no page: the table does not have them | refused |
| FILES-841 | FILETYPE"21" without FILE STATUS and USE: a locked file ends the run | message with 9/051 for 93, 9/057 for 99, 9/056 for 98 | BKCGCGRMSCS003 from 2.3 Update 2 on; that of 2.3 Update 1 lacks the paragraph | runs, told 9/065 |
| FILES-842 | FILETYPE"21", FILE STATUS and USE for the file | the USE procedure runs and sees 93, 99 or 98 | BKCGCGRMSCS003 | refused |
| FILES-843 | FILETYPE"21" IDXFORMAT"0" with FILE STATUS | statuses of RM/COBOL, no warning about the format | BKCGCGRMSCS003: FILETYPE decides | refused |
| FILES-844 | FILETYPE"21" after the SELECT, with FILE STATUS | stays refused | HRCDRHCDIR37: no page tells which counts | refused |
| FILES-845 | FILETYPE"21" with FILE STATUS in 2.2 Update 2; in 2.3 | refused; runs | HRLHLHDRMF01U923 (ED 2.2 U2) does not name FILETYPE, that of 2.3 does | refused |
| FILES-846 | RM or RM"ANSI" with FILE STATUS in 2.3 (level 18), without FILETYPE"21" | runs, statuses unchanged | HRLHLHDRMF01U923 (ED 2.3): only DIALECT"RM", FILETYPE or CONVERTSTATUS | refused, wrongly (ir files.rs: the limit is level 18, has to be 17) |
| FILES-847 | an EXTERNAL file, one program with FILETYPE"21", one without, FILE STATUS in one of them | refused | no page tells whose statuses count | refused where the one with 21 has FILE STATUS |
| FILES-848 | DIALECT"RM": RECORD DELIMITER IS LINE-SEQUENTIAL or BINARY-SEQUENTIAL, ORGANIZATION SEQUENTIAL or none | the file is of that kind; no UFI053. The run stays refused for the dialect | GUID-C343BC7C | refused, UFI053 told besides |
| FILES-849 | DIALECT"RM": the clause against ORGANIZATION LINE or BINARY or RECORD SEQUENTIAL; another word | ignored | GUID-C343BC7C | refused for the dialect |
| FILES-850 | the clause without DIALECT"RM" | as now (UFI053 from 4.0 on) | HRLHLHPDF209, GUID-C343BC7C | as FILES-482, 483 |
| FILES-851 | DIALECT"RM": CODE-SET in SELECT; also in the FD with the same alphabet, with another one | read as that of the FD; another one is an error | GUID-B364669E | the clause is not read |
| FILES-852 | CODE-SET in SELECT without DIALECT"RM" | refused, told: only with DIALECT"RM", move it to the FD | sjz1742952238557, GUID-B364669E | refused, "code-set is e" |
| FILES-853 | OPEN and CLOSE WITH NO REWIND of a record sequential file, with RM too | 07 as now | HRLHLHDRMF01U918, HRLHLHPDF807 | runs |
| FILES-854 | CLOSE WITH NO REWIND of a line sequential file without DIALECT"RM" | OPEN QUESTION 2 | HRLHLHPDF807 (record sequential only), sjz1742952238557 ("cannot specify") | runs |
| FILES-855 | FILETYPE"21" RM"ANSI", FILE STATUS and USE, record locked by another run | no waiting: 99 and the USE procedure | HRLHLHDRMF01U924, HRCDRHCDIR5P | refused |
| FILES-856 | INTEROP=RM in extfh.cfg, fixed record sequential files | runs, the same bytes under any tag | GUID-D5474B13; User's Guide 12, p. 248 | the line is refused |
| FILES-857 | INTEROP=RM, line sequential files | OPEN QUESTION 3 | User's Guide 12, p. 248 | the line is refused |
| FILES-858 | INTEROP=RM, a program which opens a variable sequential, relative or indexed file | refused at its start, under any tag | User's Guide 12, pp. 248, 254; GUID-D5474B13: INTEROP wins over IDXFORMAT | the line is refused |
| FILES-859 | INTEROP=ACU; INTEROP=rm | refused as now; ignored ("invalid values are ignored") | GUID-D5474B13 | the line is refused |

Rules which no page settles:

1. **FILES-840**, statuses of a full disk, a corrupt index and a broken pipe with FILETYPE"21". Proposal: a registered point, decided when it happens: refused by default (the run ends there and says so), `unguaranteed` keeps 9/nnn. It cannot be told before the run.
2. **FILES-854** is told by the pages but runs today. Proposal: leave it running, so nothing is lost, and have `check` warn. To refuse it follows the pages and stops existing programs.
3. **FILES-857**, line sequential files with INTEROP=RM. The brief says p. 248 describes them. It does for RM/COBOL, by the device of ASSIGN: trailing spaces stay for DISC, DISK and RANDOM and go for PRINT, PRINTER and others, reading for some devices fills to the longest record, tabs have their stops at 8, 12, ... 72 (every 8 columns in the File Handler, FILES-204), a record with CR, LF, FF or SUB is not written (97, 01 in Appendix A, which BKCGCGRMSCS003 does not have). No page read tells what a program compiled by Micro Focus passes on as the device, and for ASSIGN TO "name" alone it is not told here either. Proposal: refuse line sequential at the start with INTEROP=RM, run only fixed record sequential. Searched so far: the pages of `reference/micro-focus` which name RM/COBOL, User's Guide 12, Language Reference 12 pp. 79 to 85. The full search (skill evidence-search) is still to be done before the refusal.

Not in the table: what else only DIALECT"RM" changes for files (OPEN waits only with USE and FILE STATUS, an error ends the run despite FILE STATUS, `sjz1742952238557`), as no program with it runs; CONVERTSTATUS=rmstat and COBFSTATCONV=rmstat, which stay refused.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.

### Web search for FILES-840 and FILES-857 (manual-researcher, 2026-12-29)

Neither is settled. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

**FILES-840** (full disk, corrupt index, broken pipe with `FILETYPE"21"`): register the point, refused by default. 9/nnn is not the best value for `unguaranteed`; the statuses of RM/COBOL have more for them.
- A moderator of the vendor (C. Glazier, 5 January 2012, https://community.rocketsoftware.com/rocket-visual-cobol-28/migration-from-rmcobol-working-with-the-rm-cobol-file-handler-15987): with the RM file handler "you should receive the same ANSI85 status codes that are returned from RM COBOL programs". The question was on 35 for a missing file, and he calls the documentation incorrect there, so it is no rule for these cases.
- RM/COBOL User's Guide 12, Input/Output Errors:
  - full disk: 34 for a sequential file (PDF page 452), 24 for a relative or indexed one (PDF page 451);
  - corrupt index: 98 (PDF pages 463, 464);
  - broken pipe: no status of its own. "Broken pipe" is error 29 of the C library (Table 39, PDF page 467), and errors of the operating system are given as 30, "permanent error" (PDF page 452). So 30 would be an inference.
- For comparison, the numbers of Micro Focus itself (D. Sacre, 2013, https://community.rocketsoftware.com/rocket-net-express-server-express-30/error-codes-delivered-by-cbl-routines-22724): 9/007 "Disk space exhausted", 9/041 "Corrupt index file", 9/042 "Attempt to write on broken pipe". The article is on the CBL_ routines, not on `FILETYPE"21"`.
- BKCGCGRMSCS003 has none of the three.

**FILES-857** (`INTEROP=RM`, line sequential files): keep the proposal, refused at the start.
- INTEROP (GUID-D5474B13, Visual COBOL 11.0 ja): with RM all file organizations of the folder use RMFM, the file handler of RM/COBOL. It does not name line sequential files, nor what is passed on as the device of ASSIGN.
- Articles and threads read, none with a word on line sequential files under INTEROP: 11014 ("all files"), 22951 (example only), 11903, 1651, 16413. Thread 6952 tells that RM/COBOL keeps trailing spaces which Visual COBOL removes, for files of the Micro Focus file handler.
- Trailing Blanks in Line Sequential Files (BKCGCGRMCIS002F001, title from the results, not in `reference/`, not read: 403). By the summary it compares the two systems and does not name INTEROP.
