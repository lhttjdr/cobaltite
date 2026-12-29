---
id: T0922
title: Micro Focus - OPEN REVERSED, DELETE FILE, START WITH SIZE, split keys, SUPPRESS, LINE ADVANCING FILE, ASSIGN TO DISK
short: MF 被拒绝的文件写法
batch: 297
state: blocked
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0922-refused-forms
branch: t0922-refused-forms
depends: [T0894, T0919, T0921]
claims: []
size: M
estimate_h: 7
progress: 60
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

## Log

- 2026-12-29 13:52: blocked: the join of T0921 and T0990 (`koopa-rs-join-t0990-t1104-t0669`) has only throwaway commits. Progress 60: all written but row 844, nothing compiled.
- 2026-12-29 12:45: points, rows, guide and docs written; waits for the join of T0921 and T0990, and for a place on the machine.
- 2026-12-29 11:45: worktree from d71e71e8d (T0921, T0990). Code only, no machine.
- 2026-12-29 11:44: review of the table and the web search taken in; what stays open is listed under Cases. Code waits for T0921.
- 2026-12-29 11:31: rows moved to FILES-800 to 854.
- 2026-12-29 11:32: case table written from the pages and a search of reference/micro-focus (REVERSED, DELETE FILE, key length, part record, record 0, CLOSE WITH LOCK). No code, no program run. Code waits for T0921.

## Result
State at 12:45: code, rows, points and docs are written. Nothing is compiled or tested, nothing is committed.

- **Tree:** `/home/demo/Workspaces/koopa-rs-t0922-refused-forms` on d71e71e8d (T0921 and T0990 uncompiled); snapshot b513398fb (`refs/snapshots/t0922`), patch `~/.cobaltite/patches/batch295/t0922-all-code-on-d71e71e8d.patch`. It goes on top of the join of T0921 and T0990 (`koopa-rs-join-t0990-t1104-t0669`); on f8c6d4dc7 alone it conflicts.
- **Written:** REVERSED, DELETE FILE, START WITH SIZE, split keys, ASSIGN TO DISK, VALUE OF FILE-ID, LINE ADVANCING FILE, 9/018 for a cut last record, 9/129 for WRITE of record 0; in run, compiled and Java. Points UFI061 to UFI065, UFI067, UFI068. Rows FILES-016, 028, 033, 034, 051, 065, 103, 107, 127, 158, 165, 800 to 843 and 856 to 867. Guide, inventory, evidence, compatibility and design pages.
- **Not written:** row 844 (graph and `check` name the parts of a split key). `Unspecified.java` has to be generated. BKMAMASCODS004 is not in `reference/`, and nothing cites it any more.
- **Affected:** see docs/using/files.md. 9/018 instead of 04, 9/129 instead of 24; the run ends at UFI063, UFI064, UFI067 and UFI068, which ran before. VALUE OF FILE-ID beside a name in ASSIGN counts, and `check` reports it as an error; before, it was ignored.
- **Machine**, in this order: `cargo check --locked --workspace --tests`; `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` (copy `crates/cobaltite-java/src/Unspecified.java` back); `cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases`; `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_assign_printer --test mf_organization`; `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime -p cobaltite-semantics -p cobaltite-java`.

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
