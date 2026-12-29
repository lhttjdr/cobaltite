---
id: T0922
title: Micro Focus - OPEN REVERSED, DELETE FILE, START WITH SIZE, split keys, SUPPRESS, LINE ADVANCING FILE, ASSIGN TO DISK
short: MF 被拒绝的文件写法
batch: 297
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0922-refused-forms
branch: t0922-refused-forms
depends: [T0894, T0919, T0921]
claims: []
size: M
estimate_h: 7
progress: 100
commits: [602b5b3c8]
actual_min: 267
updated: 2026-12-30 03:13
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defects 10 and 12 (six rows accepted without a word: search, then register or correct).
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

Rows and pages only; no code, nothing run. Numbers from FILES-800 on (T0921 uses 636 to 712, T1099 730 to 739, T0990 740 to 762, T1045 520 to 551). Each row in run, compiled and Java. "ED" = Enterprise Developer 2.1 en, "SE" = Server Express 2.0. Existing rows which turn from `defect` to `ok` stand first in each group.

**OPEN INPUT REVERSED** (HRLHLHPDFA07 ED: only fixed-length record sequential files; positioned at the end; READ gives the last record first)
- 033, 034 (exist): cccc/bbbb/aaaa/end; an empty file: 00, then 10.
- 800: records of the file longer than one buffer, 3000 records: all of them, last first.
- 801: missing file: 35; 802: OPTIONAL and missing: 05, the first READ at end (HRLHLHPDFA07). 034's 00 and 10 for an empty file, and 35 for a missing one, are also in the table "Cross Reference of File Status Setting" (`BKMAMASCODS004`, Enterprise Developer 2.3 U1 ja), row SEQ SEQ, OPEN I/O REVERSED.
- 803: CLOSE, then OPEN INPUT without REVERSED: first record first.
- 804: `OPEN INPUT f REVERSED g`: only f is reversed (general format).
- 805 refused: ORGANIZATION LINE SEQUENTIAL; 806 refused: RECORD VARYING, or records of two lengths with RECORDMODE"V"; 807 refused: relative and indexed. The page says "can be used only for". `fhexfh` SE lists operation 08 for L and S; the rule of the language is the narrower one and holds.
- 808: a last part record (`aaaabb`): no page tells where the reversed reading starts. Unsettled: refuse at the READ, new point.
- 809 refused: READ PREVIOUS and START in a sequential file: READ of a sequential file has no PREVIOUS (HRLHLHPDFB02), START is not available for it (HRLHLHPDFC05).

**DELETE FILE** (HRLHLHPDF80C; format `DELETE FILE file-name ...`)
- 051 (exists): the file is gone, OPEN INPUT gives 35.
- 810: status after success 00 (`fhexfh` SE, operation F8 has a file status as output).
- 811: two files in one statement, both gone.
- 812: open file: 9/029, "Attempt to delete open file" (HRERRHRERR0V ED 7.0 en, `fhscod` SE); the file stays and can still be read.
- 813: missing file: 35 (RT013 "File not found", `fhscod` SE). An inference: no page ties it to DELETE FILE.
- 814: after CLOSE WITH LOCK: 38 (RT210 "File is closed with lock", `fhscod` SE), the same inference as 813; the page forbids the statement (HRLHLHPDF80C).
- 815: allowed after CLOSE without a new OPEN (HRLHLHPDF807).
- 816: open file with a USE procedure. Only the IL page says that it is not performed (`sjz1742952238557` ED 12.0), which implies that native code performs it; no page says so directly. Depends on T0921's rule for USE.
- 817: indexed file: data and index are both gone, as OPEN INPUT 35 and as no file is left in the folder.
- 818: a file whose name is an item (ASSIGN dynamic): the name at the time of the statement. By analogy with OPEN; to be searched.
- 819: a file with a second SELECT which is open: not told. Same question as 028.
- 820 refused: a sort file (SD). To be searched.

**START WITH SIZE** (HRLHLHPDFC05: number of characters of the key used; identifier-1 an elementary integer item. `fhexfh` SE, fcd-key-length: the leading part, "greater than zero and no bigger than the key being used")
- 158 (exists): SIZE 1, 00/ba3333.
- 821: SIZE in an item; 822: SIZE equal to the length of the key: as without SIZE.
- 823, 824: `>` and `>=` with SIZE 1 on aa, ba, bb with `bz`: `>` invalid key 23; `>=` ba3333.
- 825, 826: `<` and `<=` with SIZE 1: `<` aa1111; `<=` the last record that satisfies it, bb4444.
- 827: ALTERNATE key with SIZE, then READ NEXT goes on by that key.
- 828: split key with SIZE that ends inside its second part.
- 829: SIZE 0 and 830: SIZE larger than the key, by an item: outside the range of `fhexfh`, no result told. Unsettled: refuse at the statement, new point; as a literal `check` tells it.
- 831 refused: SIZE with a relative file (fcd-key-length is for indexed files); 832 refused: SIZE item with decimals or a group.

**Split keys** (HRLHLHPDF209: only in START and READ; items in a record of the file, none of variable size, within the minimum record size; joined in the order given. HRLHLHPDFB02, HRLHLHPDFC05. Example: HP COBOL 5.0 `additional-topics-51`, `fullname = surname forename`)
- 165 (exists): order of the parts, READ KEY, START.
- 833: ALTERNATE RECORD KEY split, with and without DUPLICATES (22 without).
- 834: WRITE of the same split key: 22; 835: REWRITE and DELETE find the record by it.
- 836: a part that is a table item: all its occurrences (general rule of format 4).
- 837: REWRITE that changes a part of an alternate split key: the new order.
- 838: the name qualified by the file, two files with the same split-key-name.
- 839: a record shorter than the key's last part, RECORD VARYING: refused by the minimum-size rule.
- 840 refused: the split-key-name in MOVE, DISPLAY or IF; one message, not "KEY is only for reading by a key" beside it.
- 841 refused: a part in WORKING-STORAGE; 842 refused: a part with OCCURS DEPENDING ON in it.
- 843: the file opened with a single key where a split key was written: 39 by default (KEYCHECK, HRCDRHCDIR3Z); beside FILES-040 to 042, 284, 285.
- 844: the graph and `check` name the parts as read by READ KEY and START.

**ASSIGN TO LINE ADVANCING FILE** (HRLHLHPDF209: carriage return first, AFTER ADVANCING 1 LINE by default; `fhorgs` SE: trailing spaces removed, x"0D" ends each record, "should not be opened for INPUT or I/O")
- 219 (exists): `\r\nab\r\ncd\r`. The code has `Organization::LineAdvancing` for SEQUENTIAL"ADVANCING", so this form may only need the way to it.
- 845: the same bytes as SEQUENTIAL"ADVANCING" gives for the same program.
- 846: BEFORE 2, AFTER PAGE; 847: trailing spaces removed, a record of spaces is x"0D" alone.
- 848: name in an item; 849: OPEN EXTEND writes x"0D" too: "the OPEN statement causes a x"0D" to be written" (`fhorgs` SE; Sun COBOL 3.2 `file.1`), without an exception.
- 850 refused: OPEN INPUT and I-O (exists in `crates/cobaltite-ir/src/files.rs:51`; a test at its place).
- 851: `LINE ADVANCING "f.dat"`: FILE is an optional word (diagram of HRLHLHPDF209), so as 219.

**ASSIGN TO DISK** (HRLHLHPDF209)
- 224, 225 (exist): the name of the SELECT; VALUE OF FILE-ID.
- 852: VALUE OF FILE-ID with an item of WORKING-STORAGE: its content is the external name (HRLHLHPDF40S); an item elsewhere is refused.
- 853: the name in the folder is in upper case: "the logical (internal) filename is folded to upper case by the Compiler" (`fhname` of Object COBOL 4.1; `system-reference-1-59` of COBOL for UNIX on HP MPE/iX 5.0, a reprint). HRLHLHPDF209 ("the same as file-name-1") does not contradict it. For UFI016 (PRINTER) it is an inference: UFI016 stays a point, with this sentence in its evidence.
- 855 refused: VALUE OF FILE-ID with an item outside WORKING-STORAGE (HRLHLHPDF40S).
- 854 refused: `DISK "f.dat"` with VALUE OF FILE-ID: "cannot be used" where ASSIGN has a name (HRLHLHPDF40S).
- DISK FROM an item belongs to T0988.

**SUPPRESS** (166) belongs to T0990 (`docs/evidence/micro-focus.md#mf-sparse-keys`).

**Accepted without a word** (defect 12 of T0894)
- 065: settled, 9/018 (RT018, `emrunt` and `fhscod` SE): correct it. The row says so already.
- 016: pages contradict each other (HRLHLHPDFA07 rule: created; its table and HRLHLPDF613U907: 35): register, value 35.
- 127: 45 (HRLHLPDF613U908) against 44 (`fhscod`): register, value 44, as now.
- 103: 21 and 22 both fit: register, value 21, as now.
- 107: WRITE of record 0: 9/129, not 24. RT129 "Attempt to access record zero of relative file (Recoverable)" (`emrunt` SE; `system-reference-2-58`; COBRT129, title of HRERRHRERR2O in `toc.json` of ED 8.0). 24 is for a number beyond the boundaries (HRLHLPDF613U906, `fhscod`).
- 856 READ, 857 REWRITE, 858 DELETE of record 0: 9/129 by RT129, or 23 as "that record does not exist": both fit. Rows of their own; to be registered unless a page decides. START with 0 has 2/3 in the table of `BKMAMASCODS004`.
- 028: CLOSE WITH LOCK and another SELECT of the path; HRLHLHPDF807 speaks of the file, HRLHLPDF613U907 of "a file previously closed with lock": register, value 00, as now.
- 016, 028, 103 and 127 stay open after the search below and are to be registered. A default refusal stops programs that run today: each needs its line in docs/using.

**Open after the search, to be registered:** 808 (part record with REVERSED), 829 and 830 (SIZE 0, SIZE larger than the key), 016, 028, 103, 127. 819 (DELETE FILE beside an open second SELECT) goes with 028.

**Search record** (for `docs/evidence/README.md`, with the code)
- Manuals: all of `reference/micro-focus`, all versions, for REVERSED, DELETE FILE, key length, part record, record zero, CLOSE WITH LOCK, KEYCHECK, LINE ADVANCING, FILE-ID, upper case of file names.
- Samples: `personal-cobol-1.1`, `community`, `dialog-system`, `reference/oracle/procobol-samples`: none of the forms is used. No manual has a program with OPEN REVERSED, DELETE FILE or START WITH SIZE.
- Web, headless Chromium, English, Japanese and Chinese, 24 queries for the forms and for their effects:
  - Yahoo! JAPAN answered. It led to `BKMAMASCODS004` (amc.rocketsoftware.co.jp, `manuals/ED23U1/html/`) and to the texts of RT129.
  - Appendix B of Revolve (`mascod.htm`): statuses of servers, none for these points.
  - community.rocketsoftware.com, own search: nothing on them.
  - Bing: no useful answer. Google, DuckDuckGo, Brave, Mojeek and Startpage: refused or asked for a proof that no robot searches.
- `BKMAMASCODS004` ("Cross Reference of File Status Setting") is an id of the tables of contents of ED 7.0 and 8.0, but the page itself is not in `reference/`; a copy (ED 2.3 U1 ja) is in `~/.cobaltite/scratch-moved/t0922/web/pages/m004.html`. It has to be added (README, SHA256SUMS, S3) before a row cites it. No row or doc cites it yet.

## Time

- 2026-12-29 11:27 → 11:30 runtime-engineer
- 2026-12-29 11:31 → 11:44 runtime-engineer (with T1045 and T1082)
- 2026-12-29 11:45 → 12:06 runtime-engineer
- 2026-12-29 12:10 → 13:52 runtime-engineer (with T1045, T1081, T1082)
- 2026-12-29 18:13 → 19:30 runtime-engineer
- 2026-12-29 19:37 → 19:50 runtime-engineer
- 2026-12-29 19:50 → 20:28 runtime-engineer
- 2026-12-30 01:17 → 01:58 procobol-engineer: point 11 of the unit test review (time in T0913)

## Log

- 2026-12-29 20:28: 602b5b3c8 on refs/join296/47, all 12 points; tested on i-09b3a4dcb258c93d6. The results of run were compared with those of cf24bf574 alone: 43 more programs change, all told.
- 2026-12-29 19:49: told to run on i-0ffaef6022ffedd59 only; it is not up any more (`pool.sh list` has only i-0a43f3a44aff3abcc, with the last part of the full test). Nothing ran. Blocked until a machine is named.
- 2026-12-29 19:46: all 12 points written (code, 38 rows, a two-run test, guide, design, evidence), nothing compiled: refs/snapshots/t0922-r2 on refs/join296/47. The run is ready in `~/.cobaltite/scratch-moved/t0922/r2/run.sh`, the commit message beside it (`msg`). Waits for the end of the full test.
- 2026-12-29 19:37: returned, round 1 of 2 (`~/.cobaltite/patches/batch297-review-T0922.md`, 12 points). Goes onto refs/join296/47; no pool until the full test of 296 has ended.

- 2026-12-29 19:30: 36317d900 on refs/join296/43. The pool is closed for the full test of batch 296, so nothing further was started.
- 2026-12-29 19:22: the machine of the first run on tree 42 went away; run again on tree 43.
- 2026-12-29 19:07: the whole table files.tsv found what the changed cases did not: `notOptional()` of an indexed or relative file did not compile in Java.

- 2026-12-29 18:14: goes on for batch 297 on refs/join296/30 (83b71b8b0).

- 2026-12-29 13:52: blocked: the join of T0921 and T0990 (`koopa-rs-join-t0990-t1104-t0669`) has only throwaway commits. Progress 60: all written but row 844, nothing compiled.
- 2026-12-29 12:45: points, rows, guide and docs written; waits for the join of T0921 and T0990, and for a place on the machine.
- 2026-12-29 11:45: worktree from d71e71e8d (T0921, T0990). Code only, no machine.
- 2026-12-29 11:44: review of the table and the web search taken in; what stays open is listed under Cases. Code waits for T0921.
- 2026-12-29 11:31: rows moved to FILES-800 to 854.
- 2026-12-29 11:32: case table written from the pages and a search of reference/micro-focus (REVERSED, DELETE FILE, key length, part record, record 0, CLOSE WITH LOCK). No code, no program run. Code waits for T0921.
- 2026-12-30 01:58 procobol-engineer: e04ffb635 on unit297-sql: Java takes the name in the item when the statement fails; also CLOSE, and an item changed after CLOSE. FILES-1030 to 1037.

## Result

### Round 2

Commit 602b5b3c8 in `t0922-refused-forms`, one commit on refs/join296/47 (cf24bf574). All 12 points of the review are done; rows FILES-992 to 1020 are new. Points left: UFI064, 065, 066, 067, 069. UFI063 and UFI068 are gone; they were never in main, so they are not in `[retired]`.

- **Tested on the state just before the commit** (it lacked a warning's correction, three trailing spaces in files.tsv and the regenerated Unspecified.java): the whole of file_cases (30, all tables), cobaltite-runtime, semantics names and uses, interp mf_assign_printer, mf_one_path, mf_organization, mf_record_locks, micro_focus, java files_and_calls, keyed_and_sorted, mf_record_locks, micro_focus, unspecified, cli compile, graph, java_names, two_runs. Green but for design_cases (the three spaces).
- **Tested on 602b5b3c8:** 6 file cases, the tables graph, call, control, table and directive, policy_of_file, rules, user_rules, unspecified, semantics, check_for; interp and java suites (`run2.sh`), three_ways for two programs: 30 `test result: ok`, no failure, no warning.
- **precheck against cf24bf574 (`--no-tests`):** commit, text, check, clippy, rules ok (45 passed, 7 binaries); **results FAILED**: 1888 changed, 117 told, 1771 told by no commit.
- **These 1771 are not from this commit:** `results_of_run` on cf24bf574 alone changes 1845 programs, on 602b5b3c8 the same 1845 and 43 more, and all 43 are told in the commit. No program of the 1845 has another result with this commit.
- **Not run:** golden, NIST, the whole of three_ways. **Not checked:** FILES-949 (`\r\r\n` with LINE ADVANCING EXTEND) against the pages of Object COBOL 4.1.
- **Affected** (docs/using/files.md, examples tested): WRITE of record 0 gives 9/129 and no INVALID KEY, before 24; OPEN EXTEND of a missing file with NOT OPTIONAL makes it, 05, before 35; the run ends at UFI064 and UFI067, where it went on before. UFI065, 066 and 069 stand in statements which were refused before.
- Scripts and logs: `~/.cobaltite/scratch-moved/t0922/r2/`.

### Round 1 (replaced by round 2 where they differ)

Commit 36317d900 in `t0922-refused-forms`, one commit on refs/join296/43. The same change on tree 34, before the RM statuses: `refs/snapshots/t0922-on34`.

**Numbers:** the rows under Cases and in the web search have old numbers. In the repository they are FILES-900 to 950, 970, 972, 973, 975 to 991 (951 to 964 belong to another task). Points: UFI063 extend-not-optional, 064 lock-and-another-select, 065 start-size-out-of-range, 066 reversed-part-record, 067 rewrite-other-length, 068 record-zero, 069 delete-file-open-elsewhere.

- **Done:** REVERSED, DELETE FILE, START WITH SIZE, split keys, ASSIGN TO DISK without a name, LINE ADVANCING FILE, 9/129 for WRITE of record 0, 9/029 for DELETE FILE of an open file; in run, compiled and Java. New rule of the dialect `file-forms-of-micro-focus` (`dialects/*.toml`), as no code may ask for the dialect. VALUE OF FILE-ID, DISK FROM and 9/018 came with other tasks.
- **RM statuses:** with FILETYPE"21" 9/029 and 9/129 are UFI061; accepted, 41 and 24 (RM/COBOL User's Guide 12, pp. 427 and 423).
- **Tested on tree 43 (f9e73e188):** check without warnings; the changed cases with FILES-012, 013 and 951 to 964; the other tests of file_cases (29); cobaltite-runtime; semantics uses, names; interp mf_organization, mf_assign_printer, mf_one_path, mf_record_locks; java unspecified, keyed_and_sorted, files_and_calls, mf_record_locks; cli java_names, graph, compile, two_runs; cobaltite-rules. All green.
- **36317d900** differs from f9e73e188 only in `operation_places` of `crates/cobaltite-java/src/data.rs`: the variants are named instead of `_`, which clippy asked for. Run on it: 8 cases, keyed_and_sorted, files_and_calls, green.
- **Not run:** the whole table files.tsv on tree 43 (on tree 34: 2 of 1013 red, FILES-012 and 013, corrected and green since), golden, NIST, the whole of three_ways.
- **precheck of f9e73e188:** commit, text, check, rules ok; clippy failed (corrected; on 36317d900 clippy is ok, the rest as before); results failed for 1771 programs which no commit tells. On tree 34 a run without this change was compared: all changes which came with it are told in the commit. On tree 43 that comparison was not made.
- **Affected:** docs/using/files.md. WRITE of record 0 is 9/129 and no INVALID KEY, before 24; the run ends at UFI063, 064, 067 and 068, where it went on before. UFI065, 066 and 069 stand in statements which were refused before.
- **Open:** BKMAMASCODS004 is not in `reference/`; nothing cites it.

### Web search for the open points (manual-researcher, 2026-12-29)

**FILES-103 is settled: 21, no point.** The others stay open and are to be registered as planned. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

- **FILES-103** (OUTPUT in sequential access, the same key again): the key has to be greater than each earlier one, so an equal key is a sequence error, status 21.
  - NOSEQCHECK (HRFLRHEXFH1N, Visual COBOL 2.3 Update 2, Japanese): with OFF, the default, the prime key of each record written to a file with ACCESS SEQUENTIAL, opened for OUTPUT or EXTEND, must be greater than those of all records before it; if they are not written in order, status 21 is returned.
  - `fhcnfg` of Net Express 5.1 WP1: "whether a check is made that the primary key of each new record written is greater than that of any previous key".
  - Server Express 1.0 and 2.0 (`fhcnfg`) have only "in ascending order of prime key"; the later page wins.
  - The row becomes `ok` with 21, for EXTEND too (a neighbour row). With NOSEQCHECK=ON an equal key is no sequence error; 22 is then the status left by HRLHLPDF613U906, an inference.
- **FILES-016** (NOT OPTIONAL, OPEN EXTEND of a missing file): open. Article 3002 (D. Sacre, 2016) says that OPTIONAL-FILE, the default, gives 05 and creates the file for I-O and EXTEND, and NOOPTIONAL-FILE gives 35. It does not speak of NOT OPTIONAL in the SELECT.
- **FILES-808** (part record with REVERSED): open. COBRT018 is a part record at the end of the file, without a word on REVERSED.
- **FILES-829, 830** (START with SIZE 0 or larger than the key): open, nothing found.
- **FILES-028, 819** (another SELECT after CLOSE WITH LOCK, DELETE FILE beside an open one): open. COBRT138 and COBRT210 speak of "a file which you previously closed with lock".
- **FILES-127** (REWRITE with another length): open, no result has 45 for it.
- **FILES-856 to 858** (READ, REWRITE, DELETE of record 0): open. `BKMAMASCODS004` has 2/3 for START with 0 only.
- **FILES-813** (DELETE FILE of a missing file, 35): stays an inference, no page or post has it.
- `BKMAMASCODS004` is not in `reference/` yet: it has to be added (README, SHA256SUMS, S3) before a row names it.

## Review 1 (RETURN)

T0922, 36317d900, round 1: **RETURN**. Read only: nothing was run, findings are from code and pages. Paths are in /home/demo/Workspaces/koopa-rs-t0922-refused-forms. "ED" = Enterprise Developer 2.1 en.

**Valid code refused**
1. **UFI068: READ, REWRITE, DELETE of record 0** (crates/cobaltite-runtime/src/keyed.rs:3032, KeyedFile.java `decideRecordZero`). The statements' own rules settle it: "If the file does not contain such a record, the INVALID KEY condition exists" (HRLHLHPDFB02 format 4; same in HRLHLHPDFB05 format 3 and HRLHLHPDF80B). So 23 with INVALID KEY, as before. Correct: retire UFI068, FILES-975 to 977 become 23, FILES-086 needs no level, guide row out (3 languages). `WRITE` = 9/129 can stay.
2. **`ASSIGN TO DYNAMIC DISK` / `EXTERNAL DISK` without a name** (crates/cobaltite-semantics/src/assigned.rs:203, only `word.is_empty()`). The diagrams HRLHLHPDF206IMG and 209IMG (ED) have `[EXTERNAL|DYNAMIC] DISK` alone. mf_assign_printer.rs:1101 pins the refusal of `DYNAMIC DISK`, and option-effects.md does not list it as "not yet". Correct: same name as DISK alone, rows for both words.
3. **Java only: `DELETE FILE g` while an OPTIONAL file f that is not there is open INPUT** (CobolFile.java `canBeOnePath`, used in `deleted()`). f is in `OPEN` with `openedAt` set, `isSameFile` throws NoSuchFile, that counts as "same", so UFI069 at every level. Run gives 00 (`is_same` = `Some(false)`). Correct: skip `isNotThere()` and paths that do not exist, as `isLockedAt` does; add a row.
4. **SUPPRESS on a split key, literal without ALL** (crates/cobaltite-ir/src/files.rs:611-622 with `fills_the_key`, :934). The literal is compared with the size of one part, not of the whole key. Parts of 2+2: `"****"` is refused (UFI057), while `"**"` is accepted and suppresses `****` (wrong result; FILES-891 refuses a short literal). Correct: pass `Key::length()`. No row has a split key with SUPPRESS.

**Wrong or different result**
5. **`START KEY = <first part of the key> WITH SIZE n`, n above that part's length but within the key.** Run and compiled replace the length and compare n bytes (`key_size` takes the whole key's length). Java cuts `wanted` to the part first, so it stops with UFI065. A literal passes lowering, then Java stops in mid-run. HRLHLHPDFC05 allows such a data-name. Correct: one limit in all three and in `size_of_key`; rows for n below, equal to and above the part.

**Doubt, to be decided before round 2**
6. **UFI063, EXTEND with NOT OPTIONAL.** HRLHLHPDF209: the phrase "has effect only when the file is opened input-output". HRLHLHPDFA07 on EXTEND: "If the file does not exist it is created". Together: as without the phrase, 05 and created (FILES-014, where the same table was already overruled). I read it as settled. At least the accepted value `status-35` contradicts HRLHLHPDF209, and `why` must say so.

**Refusals and forms without a test at their place**
7. UFI065, 066 and 069 have rows at the default only (FILES-929, 930, 908, 919); testing.md asks for a non-default level too. The registry test does not count.
8. No program reaches: UFI064 from `DELETE FILE` (`refused_after_lock`), UFI069 by another run, `delete_device`, REVERSED on a device or pipe (`open_device`, `refuseReversedDevice`), a split-key part inside an OCCURS DEPENDING table (`first_of_part`; FILES-942 has the group around it), `ASSIGN TO LINE ADVANCING FILE` with a relative, indexed or line sequential file.
9. Valid forms without a row: `SK SOURCE IS a b` (209IMG), qualified parts `SK = P1 OF R`, UFI063 (if kept) with an indexed or relative file, `DELETE FILE` of a missing file without FILE STATUS.

**Small**
10. UFI067 is rightly open, but its reason is wrong: HRLHLPDF613U910 does not have 44 "for it", it only leaves 45 out of the table. Visual COBOL 12.0 itself has both: 44 in gse1742952093956, 45 in xvg1742953048987. Cite these; correct "two of the three pages" in files.toml, the evidence, FILES-127 and the comments.
11. docs/using/files.md (3 languages): "or a line in `cobaltite.toml`" has no example to copy, and the test runs only `--unspecified`.
12. file_cases.rs:1706 names FILES-956; it is 975.

Checked without a finding: REVERSED (seek, end, locks, reopen), header number 4 in Rust and Java, `reversed` reset by SORT, USE and FILE STATUS of DELETE FILE, FILES-103/978 (HRLHLHPDFC0E says it too: "not greater than"), UFI061 mapping, version tables and zh/ja present. Not checked: the 1771 results, as told; whether the pages cited from Object COBOL 4.1 for LINE ADVANCING EXTEND give `\r\r\n` (FILES-949).

Proposed for cases.md: "A status point for a keyed statement: read the INVALID KEY rule of that statement's page first" and "A key of several parts: every check which used the size of the key item".

## Review 2 (PASS)

T0922, 602b5b3c8, round 2: **PASS with small points** (none blocks the batch). Read only: I ran nothing; the test counts are the author's (30 `test result: ok`). Worktree /home/demo/Workspaces/koopa-rs-t0922-refused-forms.

**The 12 points: all met by code, rows and docs**
- 1 Record 0: UFI068 is gone from code, tables and docs. READ, REWRITE, DELETE and START = give 23 with INVALID KEY, START > the first record (FILES-086, 975-977, 982-984). WRITE stays 9/129.
- 2 `DYNAMIC DISK` and `EXTERNAL DISK` are as DISK alone, also with VALUE OF FILE-ID (FILES-994 to 996). GnuCOBOL and RM's own ASSIGN are not touched.
- 3 Java skips files which are not there. Rust never enters such a file in its list (`hold` runs only if not missing), so both agree also when another SELECT makes the file later (FILES-997).
- 4, 5 SUPPRESS and SIZE use the whole key; the limit is set in the lowering, so all three ways share it (FILES-998 to 1004).
- 6 UFI063 is gone. EXTEND makes the file, I-O gives 35, NOOPTIONAL-FILE gives 35 (FILES-016, 979, 992, 993). The rule is the same in files.rs, keyed.rs, CobolFile.java and KeyedFile.java. Only MF has `created`, so other dialects do not change.
- 7, 8, 9 Each has a row or test at its place (FILES-1005 to 1020; two_runs.rs for UFI069 by another run, three ways and accepted level).
- 10, 11, 12 Sources of UFI067, the `cobaltite.toml` example (tested) and the comment are corrected; en, zh and ja agree.

**Neighbours without a finding:** data use of `START KEY = part WITH SIZE` (the key is reported as `Any`, so nothing is lost).

**Small, to hand on**
1. design/cases/files.tsv and file_cases.txt, FILES-997: only sequential files. A row with an absent OPTIONAL indexed or relative file would pin `KeyedFile.isNotThere()`. By reading, it is right. (Test gap)
2. FILES-994 to 996: only sequential files; `DYNAMIC DISK` with an indexed or relative file has no row. By reading, it is accepted (`is_keyed` leaves DISK out, crates/cobaltite-ir/src/files.rs:344). (Test gap)
3. FILES-1019: the title says one part has a name which is there twice; in the program both have. (Wording)
4. FILES-949 (`\r\r\n`, LINE ADVANCING with EXTEND) is still not checked against the Object COBOL 4.1 pages, as the author says. (Open doubt, not new)

Left to the batch, as not run by the author: golden, NIST, the whole of three_ways.
- 2026-12-29 21:13 pm: moved onto main: a9fb86c36 (branch t0922-refused-forms); cases FILES-970, 972, 973, 975 are now FILES-1021 to 1024, as main has others under these ids. Not compiled there; first run on 2026-12-30: check, file_cases, table_and_cases.
- 2026-12-29 22:20 pm: joined with the other written tasks of batch 297 in refs/join297/1 (../koopa-rs-join297); list ~/.cobaltite/patches/batch297.md. Corrections after the first compile go on that tree.

## Review 3 (RETURN)

Unit test review of unit297, 4a5cc9129. By reading, no cargo; NUM-629, 645, 648 and 649 measured again with cobc 3.2.
**T0922 RETURN (code). T0913 RETURN (code; design for its rows). T1133 RETURN (design: NUM-629; code: the rest). T1136 PASS. T1138 RETURN: no fault found, the Windows run is missing.**
Counts: 125 + 18 results, 3869 + 214 passed, 6 + 4 failed. Both commands together started every named binary. 1.91.1: exit 0.

**T1133**
1. NUM-629, design. cobc gives 027/002/007, so the row is right. All three ways stop at the 2nd INSPECT: `put_integer` (runtime statements.rs:660) and Java `Cobol.counted`. design/strings-dialects.md:30 and STF-360 have this for POINTER as a known defect; NUM-629 says `ok`. Settle one GC rule (keep the last digits, as measured) for TALLYING and POINTER, update STF-360, then code both sides.
2. NUM-645, 648, 649, code, Java only. `items_with_halves` (java/src/unused_half.rs) takes an ADD without a phrase only if `scale == 0`. Items with P get no characters, so `added_with_p` skips the check. Also put items with `scale < 0` into `checked`.
3. the_guide_on_numbers, test (arithmetic_cases.rs:753). `MOVE REC TO SHOWN(1:3)` goes to a PIC 9(5), which Java refuses (texts.rs:678/828). Make SHOWN PIC X(5) in `of_group`. The later GC `with_p` step should fail in Java until 2 is done.
4. every_point_is_asked_for, code. runtime number.rs:149-163 calls `decide(code, …)` with a variable; the scan needs the literal. Write `decide("UAR020", …)` and `decide("UAR027", …)` in the match; do not use NOT_YET_ASKED.
5. PHV-405, list. Java's tests/sql.rs includes cases.rs, so the function is not in that file. Drop the second test name; the `yes` for Java stays true.

**T0913**
6. PHV-407, list. Write `GUID-E8EED541 (Oracle Pro*COBOL Programmer's Guide 19)` and `GUID-50BE1BB8 (Oracle Database Globalization Support Guide 19)`.
7. groups_and_for, test (check_for.rs:857). `analyze` takes no `--sql` or `--dialect`. Write a cobaltite.toml with dialect and sql, as `graph_of` does (line 83), with only G.cbl as source.
8. a_table_of_tables, test (compile.rs:3018). The new refusal follows PHV-315 (7-16, PCB-00240). For `O` expect "is an item of the table R"; for `O(1)` and `O(1, 1)` the text of PHV-373 (7-3). Check R and T too: the loop stopped at the first. The remedy "write :R" is wrong here, as R is refused itself: code, small.
9. hostfor (with_the_database…, in_java…), code. FOR with single items: `first` comes from `s.text` and is "FOR" (to_database.rs:515-516; Java CobolSql.java:9883-9884). So `changes` is false and the row count is lost. Take `first` from the text without FOR, in both.
10. defects_with_the_database, design rows and files. PHV-019, 032, 039, 040, 043, 052, 060, 075, 111, 118, 129, 130, 131, 161 do what the page says: state `ok`, columns `yes`, programs to tests/oracle or oracle-refused. Three more are wrong fixtures:
   - phv042 and phv116 name `:C20-G2.X`, `:M03-G.GV`; the items are C20-X, M03-GV (also C20-Y, M03-GK).
   - phv074.out lacks the two trailing blanks of `c  zzza  `; with them it is right too.

**T0922**
11. three_ways, code (Java). READ or START of a file never opened, ASSIGN DYNAMIC W: run says `F (F)`, Java `F ()`. `named()` sets the name only at OPEN (java files.rs:881/888). The local main binary does the same, so it is older; the new program in uses.rs shows it. Give Java the item's name in the message; no line in messages.tsv.

**58 changed results:** all look meant, 15 are in no `Changed-results:` line (cause from the diff, not from old and new texts).
- T1133: policy_of_file numbers_uar020… #d2c66c63 (IBM, UAR027: 0 → 3); NUM-375, NUM-380 (UAR020 wording). Its commits have no such line at all.
- T0922: six of mf_run_time_directives `file_status_with_filetype_21`; FILES-951, 953, 955, 957, 959, 961 (UFI061 wording).

**Did not run**
- `refused_programs_share_no_object_with_the_others` (T0913): 0 tests, as oracle.rs needs `--features oracle`, and the Oracle step filters it out. My script found no shared object; run it properly and correct tests-for.py's command.
- T1138: FILES-1025, FLT-022 and CALLS-257 need a green Windows run; their Linux parts passed.
- Skipped: `a_read_only_file_system…` (needs COBALTITE_TEST_SUDO=1); no row names it. No JA16SJIS database in the Oracle suite.
No failure is an environment fault.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
