---
id: T0598
title: "RM status codes, locks and clauses under DIALECT\"RM\" (R5, split b)"
short: RM 状态码和锁
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.4
actual_min: 122
progress: 100
batch: 296
state: merged
commits: [79cb532f3]
worktree: ../koopa-rs-t0598-rm
branch: t0598-t0694-rm
depends: T0693 T0672
claims:
---

## Brief

RM status codes (BKCGCGRMSCS003), LOCK MODE AUTOMATIC/RETRYLOCK, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND; RM file formats are not described: refuse FILETYPE"21". Split before dispatch. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 12:00 → 12:08 runtime-engineer: pages, programs tried with the binary of main, case table (with T0694)
- 2026-12-29 12:09 → 12:38 runtime-engineer: code, tests, rows and docs, with T0694 and FBR-051
- 2026-12-29 12:39 → 14:04 runtime-engineer: compile and test on i-0cf62056fb373ce80

## Log

- 2026-12-29 16:01 runtime-engineer: main 71a5ff7b3 merged into the worktree with the three notes on top, NOT committed (the merge is open there), not compiled. Patch against main: ~/.cobaltite/patches/batch296/t0598-t0694-fbr051-on-71a5ff7b3-untested.patch (tree 2906a2ddd); tests for 12-30: ~/.cobaltite/patches/batch296/t0598-tests.txt. By hand: `rm-file-statuses-told` of dialects/MF.toml now holds from VC-2.3 on (dialect_rules.rs too) in place of `mf_has_rm_statuses`; meta.rs VERSION 47; POINTS_OF_OBJECTS 22; ProcessHandle and UnsupportedOperationException with java.lang.
- 2026-12-29 14:11 runtime-engineer: decision of the PM on notes of another user in /var/tmp written (Rust, Java, FBR-110 to 112, design, guide), uncommitted, not compiled and not tested; same patch file, which now has N1 to N3 too. To run besides the list of 14:08: two_runs `a_note_of_another_user_hrlhlhpdfa07` (a preloaded library tells the owner, so all three ways).
- 2026-12-29 14:08 runtime-engineer: N1 to N3 of the review written on 79cb532f3, uncommitted, not compiled and not tested (patch: ~/.cobaltite/patches/batch295/t0598-n1-n2-n3-untested.patch). To run: cargo check --tests; two_runs `a_copy_in_the_folder_of_all_follows_no_link_hrlhlhpdfa07` (new, FBR-109), `marks_of_hard_links_which_cannot_be_used_hrlhlhpdfa07`, `a_file_written_in_place_is_broken_off_hrlhlhpdfa07`, `a_full_disk_leaves_a_file_with_two_names_bkfhfhfstas008`; rules design_cases, docs_contents, manual_pages; then precheck. Waits for batch 295 on main, to resolve the conflicts once.
- 2026-12-29 14:04 runtime-engineer: committed as 79cb532f3 (base f8c6d4dc7, one commit with T0694 and FBR-051); precheck ok in 422 s. The last red test was its own expectation: Micro Focus refuses national items earlier, so SHARING in the OPEN (HRLHLHPDFA07) is now the sign of a line sequential file.
- 2026-12-29 13:30 runtime-engineer: review a605: points 1 to 5 of FBR-051 written with tests (kill and I/O error in the middle, in run, compiled and Java: green), UFI061 with a corrupt index, UFI062 at `unguaranteed`. Merged b294-fix-rest f8c6d4dc7.
- 2026-12-29 13:30 runtime-engineer: the first runs found: Java programs with only sequential files named KeyedFile without its source; FIL002 crashed on CLOSE of a window or a cursor; 2.2 Update 2 is of level 18, so the statuses are asked for by product. Corrected. Golden full runs now.
- 2026-12-29 12:38 runtime-engineer: blocked: waits for a machine. The answers to the three questions are done as told; UFI061 `unguaranteed` gives the statuses of RM/COBOL.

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

Commit 79cb532f3 in t0598-t0694-rm, base f8c6d4dc7 (b294-fix-rest).

- T0598: statuses of RM/COBOL with FILETYPE"21" by product (from 2.3 on), UFI061 (`unguaranteed`: 34 or 24, 98, 30; 30 for a broken pipe is an inference); RECORD DELIMITER and CODE-SET with DIALECT"RM"; FIL002.
- T0694: INTEROP=RM: record sequential of one length runs, line sequential and printer are UFI062, refused at each level; Java refuses INTEROP=ACU.
- FBR-051: marks in /var/tmp by device and number; a file with several names, or in a closed folder, is written in place with a complete copy, which is kept and named when the writing breaks off; the next OPEN refuses until the copy is used or deleted (`in_place.rs`, `InPlace` in `KeyedFile.java`).
- Tests of the review: `two_runs.rs` (`a_file_written_in_place_is_broken_off_hrlhlhpdfa07`, `a_full_disk_leaves_a_file_with_two_names_bkfhfhfstas008`, `marks_of_hard_links_which_cannot_be_used_hrlhlhpdfa07`, `a_corrupt_index_with_statuses_of_rm_cobol_ufi061_bkcgcgrmscs003`), FILES-860.
- Run before the commit, same product code: golden full (cobol85 510/510, cobol85_pp 459/459, koopa 1/1, koopa_free 1/1, 0 differ), three_ways 11 (1 ignored), file_cases 17, two_runs 98.
- Limits, told in the guide: containers, PrivateTmp and NFS hosts have a /var/tmp of their own.
- Not shown: the page BKCGCGRMSCS003 of 2.2 Update 2 and 2.3 (not in reference/, the mirror did not answer); the texts cite HRLHLHDRMF01U923 and 2.3 Update 1.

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

## Review 1 (PASS)

Batch 295, t0598-t0694-fbr051. By reading only: nothing compiled or run. I read the patch and the tree of 12:41, which is newer (guide rows, `file_cases.rs`). Paths are under /home/demo/Workspaces/koopa-rs-t0598-rm.

**FBR-051: RETURN**
1. **Confirmed by reading: if writing in place fails halfway, the only complete copy is deleted.**
   - Rust `crates/cobaltite-runtime/src/keyed.rs`, `write_content` (~2507-2525): `write_in_place(..)`, then `remove_file(&new)` whatever the result.
   - Java `crates/cobaltite-java/src/KeyedFile.java`, `writeContent`: the `catch` does `next.toFile().delete()`.
   - Program: OPEN I-O, REWRITE, CLOSE of an indexed file with a second name. An I/O error, quota, or full copy-on-write or sparse disk hits while the old bytes are overwritten. The file then has parts of both contents, and `.new` is gone. The rename used before could not do this.
   - Correction: once old bytes were touched, keep `.new` and name it in the message.
2. **Confirmed by reading: a kill in that moment leaves a mixed file, which the next OPEN can read as 00.**
   - It is found only if the structure is broken (9/041) or the changes file no longer fits.
   - Nothing looks at `<name>.<pid>.new`. Only `design/files-between-runs.md:183` tells it; `docs/using/indexed-files.md:144` and `execution.md:1486-1490` do not (nor zh, ja).
   - Best: OPEN refuses while the `.new` of a dead process is beside a file with several names. At least the guide must say it, and what to do.
3. **No test** of a kill or a full disk for a file with several names. Both are cases of their own now.

Asked, and in order:
- Full disk while the file grows: the extension is written first and cut back.
- Reused inode: a stale mark has no lock, so it does not count.
- Another user: the mark is 0666; an empty one can stay, harmless.
- Run and Java: same order, same names of marks.

Notes:
- If the own mark cannot be made (`/var/tmp` full, a foreign non-empty file), `one_path.rs` `apart_by_names` and Java `isApartByNames` return without looking at the others' marks. Only a writer is warned. They could still look and refuse.
- A mark that cannot be opened counts as free, without a word.
- Not told: containers, `PrivateTmp` and NFS hosts have another `/var/tmp`, so hard links are not found there.
- Doubt: Rust sums the bytes of the name, Java its UTF-8 text. A name Java cannot decode would look like a second name.
- The in-place CLOSE is for every dialect, the marks for Micro Focus only (seen in Java). A GnuCOBOL or IBM run can read a half-written file.

**T0598: PASS by reading, once its tests are green**
- The table matches BKCGCGRMSCS003 (I read the 9.0 page): 9/065 is 93; 9/071 and 9/139 are 98; 9/068 is 99.
- UFI061 is reached in the three ways, at the default and at `unguaranteed`.
- The status change is behind `rm_statuses` (FILETYPE 21), so other dialects keep theirs.
- The guide has both affected groups in en, zh and ja: the end message, and EXTERNAL files with mixed FILETYPE.
- DIALECT"RM" stays refused, so RECORD DELIMITER and CODE-SET change no program that ran.
- Note: UFI061 is driven in a program only with 9/007. 9/041 to 98 and 9/042 to 30 have only the Rust unit test; Java has its own `switch`. Add a case with a corrupt index.

**T0694: RETURN, one test**
- **UFI062 is tested at its place only at the default level**: FILES-857, the guide test, and `handler.rs:602` with `Policy::default()`. Other levels are only in the registry test (`unspecified_files.rs:417`). The policy goes a new way here (`Shape.unspecified` compiled, `Handled` in Java), so a loss would not be seen. Add FILES-857 with `--unspecified UFI062=unguaranteed`: still refused, in three ways.
- The rest is right by GUID-D5474B13 (2.3 U2): capitals only, invalid values ignored, INTEROP before IDXFORMAT. The Java change (INTEROP was ignored) is told with old, new and what to do.
- Note: the page limits INTEROP to the folder of its tag; here any tag refuses the run. The message says so.

**Outside, line for found.md**
| B | 2026-12-29 | run, compiled, Java: CLOSE of a relative or indexed file in a folder closed to the run | written in place with no copy beside it; a kill or I/O error leaves a mixed file, not told in the guide | - | review FBR-051 |

**Proposed for cases.md:** "A replacement in one step becomes a write in place: kill, I/O error and full disk in the middle; is the complete copy kept, and does the next OPEN see it?"

**Join:** `meta.rs` VERSION is 46 here; take the highest of the batch plus 1.

## Review 2 (RETURN)

Batch 295, t0598-t0694-fbr051. By reading only: nothing compiled or run. I read the patch and the tree of 12:41, which is newer (guide rows, `file_cases.rs`). Paths are under /home/demo/Workspaces/koopa-rs-t0598-rm.

**FBR-051: RETURN**
1. **Confirmed by reading: if writing in place fails halfway, the only complete copy is deleted.**
   - Rust `crates/cobaltite-runtime/src/keyed.rs`, `write_content` (~2507-2525): `write_in_place(..)`, then `remove_file(&new)` whatever the result.
   - Java `crates/cobaltite-java/src/KeyedFile.java`, `writeContent`: the `catch` does `next.toFile().delete()`.
   - Program: OPEN I-O, REWRITE, CLOSE of an indexed file with a second name. An I/O error, quota, or full copy-on-write or sparse disk hits while the old bytes are overwritten. The file then has parts of both contents, and `.new` is gone. The rename used before could not do this.
   - Correction: once old bytes were touched, keep `.new` and name it in the message.
2. **Confirmed by reading: a kill in that moment leaves a mixed file, which the next OPEN can read as 00.**
   - It is found only if the structure is broken (9/041) or the changes file no longer fits.
   - Nothing looks at `<name>.<pid>.new`. Only `design/files-between-runs.md:183` tells it; `docs/using/indexed-files.md:144` and `execution.md:1486-1490` do not (nor zh, ja).
   - Best: OPEN refuses while the `.new` of a dead process is beside a file with several names. At least the guide must say it, and what to do.
3. **No test** of a kill or a full disk for a file with several names. Both are cases of their own now.

Asked, and in order:
- Full disk while the file grows: the extension is written first and cut back.
- Reused inode: a stale mark has no lock, so it does not count.
- Another user: the mark is 0666; an empty one can stay, harmless.
- Run and Java: same order, same names of marks.

Notes:
- If the own mark cannot be made (`/var/tmp` full, a foreign non-empty file), `one_path.rs` `apart_by_names` and Java `isApartByNames` return without looking at the others' marks. Only a writer is warned. They could still look and refuse.
- A mark that cannot be opened counts as free, without a word.
- Not told: containers, `PrivateTmp` and NFS hosts have another `/var/tmp`, so hard links are not found there.
- Doubt: Rust sums the bytes of the name, Java its UTF-8 text. A name Java cannot decode would look like a second name.
- The in-place CLOSE is for every dialect, the marks for Micro Focus only (seen in Java). A GnuCOBOL or IBM run can read a half-written file.

**T0598: PASS by reading, once its tests are green**
- The table matches BKCGCGRMSCS003 (I read the 9.0 page): 9/065 is 93; 9/071 and 9/139 are 98; 9/068 is 99.
- UFI061 is reached in the three ways, at the default and at `unguaranteed`.
- The status change is behind `rm_statuses` (FILETYPE 21), so other dialects keep theirs.
- The guide has both affected groups in en, zh and ja: the end message, and EXTERNAL files with mixed FILETYPE.
- DIALECT"RM" stays refused, so RECORD DELIMITER and CODE-SET change no program that ran.
- Note: UFI061 is driven in a program only with 9/007. 9/041 to 98 and 9/042 to 30 have only the Rust unit test; Java has its own `switch`. Add a case with a corrupt index.

**T0694: RETURN, one test**
- **UFI062 is tested at its place only at the default level**: FILES-857, the guide test, and `handler.rs:602` with `Policy::default()`. Other levels are only in the registry test (`unspecified_files.rs:417`). The policy goes a new way here (`Shape.unspecified` compiled, `Handled` in Java), so a loss would not be seen. Add FILES-857 with `--unspecified UFI062=unguaranteed`: still refused, in three ways.
- The rest is right by GUID-D5474B13 (2.3 U2): capitals only, invalid values ignored, INTEROP before IDXFORMAT. The Java change (INTEROP was ignored) is told with old, new and what to do.
- Note: the page limits INTEROP to the folder of its tag; here any tag refuses the run. The message says so.

**Outside, line for found.md**
| B | 2026-12-29 | run, compiled, Java: CLOSE of a relative or indexed file in a folder closed to the run | written in place with no copy beside it; a kill or I/O error leaves a mixed file, not told in the guide | - | review FBR-051 |

**Proposed for cases.md:** "A replacement in one step becomes a write in place: kill, I/O error and full disk in the middle; is the complete copy kept, and does the next OPEN see it?"

**Join:** `meta.rs` VERSION is 46 here; take the highest of the batch plus 1.

## Review 3 (PASS)

FBR-051, 79cb532f3: PASS. By reading; nothing built or run here (your counts: two_runs 98, file_cases 17, three_ways 11).
1. Broken-off write: answered. A complete, synced `.whole` exists before the first old byte changes, stays once old bytes were touched, and the message names it. OPEN by each name, INPUT and OUTPUT, is refused. FBR-105, with a kill and an I/O error, in run, compiled and Java, for MF indexed and relative and GC indexed. A full disk leaves both names as they were (FBR-107).
2. Closed folder: the same with the copy in /var/tmp (FBR-106). If no copy can be made, a warning says so before the write. Guide in English: old, new, what to do; its message is compared with the program in all three languages.
3. Marks and hard links: the marks of others count without an own mark, and one that cannot be opened is warned about (FBR-108). Containers, PrivateTmp and NFS are told.
Notes, none holds it up:
- N1, one line, worth taking along: a failed own mark is warned about only if the run writes (`one_path.rs:1133`, `CobolFile.java:5388`), but `execution.md:1491` says a warning always tells it. With OPEN INPUT and no mark, a writer by the other name gets 00 instead of 9/065, without a word. Drop the condition in both; FBR-108 also does not check the text of this warning. C4 M0 R2 G0 U6.
- N2: the copy in /var/tmp has a predictable name and is opened with create and truncate (`in_place.rs`, `made`; Java `copied`). A file or link another user put there first is written through, so "only the user can read it" can be false. Delete it first, then create it as new only. C4 M0 R2 G0 U4.
- N3: many systems clear /var/tmp by age (systemd: 30 days by default). For a closed folder, copy and note then go, and the mixed file opens without a word. Add a line to the guide. C4 M0 R2 G0 U4.
