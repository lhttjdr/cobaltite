---
id: T1022
title: Micro Focus library: byte-stream files
short: MF 库例程：字节流文件
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t1022-library-byte-files
branch: t1022-library-byte-files
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java]
progress: 100
commits: [0a9e6f601]
batch: 295
---

## Brief

CBL_CREATE_FILE, CBL_OPEN_FILE, CBL_READ_FILE, CBL_WRITE_FILE, CBL_CLOSE_FILE, CBL_FLUSH_FILE, with file handles, offsets, flags, deny modes and return codes of the pages; the restriction of --input and the folder rules of run hold here too. Research, case table, then run, compiled and Java; data flow; compatibility tables.

## Log

- 2026-12-29 10:58 runtime-engineer: worktree from batch294 (cc1a57c89); code only, no machine. The case table design/cases/mf-library-byte-streams.tsv (75 rows, reviewed twice) is the one which is built.

## Time

- 2026-12-29 12:28 → 13:18 runtime-engineer: joined tree on the pool, returns, one commit
- 2026-12-29 10:58 → 11:20 runtime-engineer (code, tests, docs; nothing built)
- 2026-12-29 12:09 → 12:28 runtime-engineer (with T1023: returns, web search, join; nothing built)

## Result

- 2026-12-29 13:18: the routines are in 0a9e6f601. The first run found and corrected: Java left the handles open at the end of the run, so lock files stayed; the cases with one ID shared a folder. Changes which cannot be read stop each routine too (MLB-079).
- Not corrected, met here: a constant of level 78 in the VALUE of a condition-name (`78 tru value 1.`, `88 eof value tru`) is refused, `not supported: value tru`; the example of the vendor (HRCLRHCALL7C) has it, the test writes 1. Java: MOVE ALL "ab" to an item of 100000 bytes gives a constant which javac refuses (`constant string too long`).
- Tree ../koopa-rs-join-library-295, branch join-library-295, base f8c6d4dc7. Precheck ok; tests of the changed crates and tables 100 % passed; three_ways and the whole workspace not run.
Written in full, uncommitted in the worktree; never compiled. Points UCA051 to UCA056. A copy: ~/.cobaltite/patches/batch295/t1022-untested.patch. Left: a machine, `Unspecified.java` made anew, the tests, commit, precheck.
- 2026-12-29, return written, NOT COMPILED OR TESTED: `/home/demo/Workspaces/koopa-rs-join-library-295` (branch join-library-295 on f8c6d4dc7, uncommitted), patch `~/.cobaltite/patches/batch295/join-library-295-untested.patch`. "a.dat/" is no file in Java either (MLB-077); changes left beside a file are refused before anything is done (MLB-078); a reader which denies writing is kept from a COBOL file which writes and shares, and the other way round (MLB-050); VERSION 46; web search recorded.

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-byte-streams.tsv` (45, 17 unsettled), page `design/mf-library-byte-streams.md`, evidence `#mf-library-byte-streams`; commit 3d366d563 in `t0997-mf-research`. To decide: a read at or over the end of the file (the example of the manual does it for its last block), and access-mode 2 of CBL_CREATE_FILE (page: must be 0; its example passes 2).

### Decisions (PM, 2026-12-29)

- CBL_CREATE_FILE: access-mode 0 (page) and 2 (example of the same page) run, others are refused.
- A read over the end runs, as the example of the vendor does it: the bytes there are given, and RETURN-CODE is marked as not known: a look at it is a registered point, refused by default.
- A read that begins at or behind the end: the same mark, the buffer is left.
- Java: a COBOL `OPEN` of "a.dat/" opens a.dat (`Path` drops the separator), run gives 30; `OPEN OUTPUT` would empty it: a wrong result, by reading.
- `side_state` takes a side file which cannot be read as none; d8d8c5a37 (T0952) changes that and is not in the joined tree.

## Review 1 (RETURN)

Case tables T1021, T1022, T1023 (19e36d712, 3d366d563, 8cc73e68c), by reading only. **All three: RETURN.** Main reason: the later manual was not read.

For all three
1. **The page of each routine can be read.** `reference/micro-focus/enterprise-developer-7.0-en/toc.json` lists them, and docs-be.rocketsoftware.com answers 200 (`/bundle/enterprisedeveloper_dg4_70_html/page/<id>.html`; the 11.0 and 12.0 bundle names I tried give 404). The evidence says only that microfocus.com answers 403. ED 7.0 is later than SE 4.0 SP2 and settles several `unsettled` rows. My copies: /tmp/claude-1000/s/124976812947/scratchpad/revlib/web. Mirror the pages into `reference/`, then redo the rows.
   - IDs, all `HRCLRHCALL` + : key 18; return code as file status 7J; byte streams 04, example 7C; CREATE 1O, OPEN 3G, READ 3K, WRITE 57, CLOSE 1K, FLUSH 25, locks 2K/28/4H; logic 0E; text 13, TOUPPER 53; CHECK 1I, COPY 1M, CREATE_DIR 1N, DELETE_DIR 1R, DELETE 1S, GET_CURRENT_DIR 2C, RENAME 3R, JOIN 2S, SPLIT 4D, LOCATE 2T, SPLTJOIN 0B.
2. **No row for the call itself** (list at the end).
3. **Data flow rows** (MLT-032 to 034, MLB-041 to 043, MLF-064) have no `check` and `graph` columns, so they cannot say where they are tested.
4. **"Folders of run"** (MLB-040, MLF-062/063, your T1023 decision): I found no such rule in `docs/using/input/README.md`. There, `files` is keyed by the name after ASSIGN, and a file not in it is an error unless `other-files = "environment"`. Define which name a routine looks up, and what holds without `--input`. MLF-003/017 (missing file: "not 0") and MLF-062 (file not named: refused) contradict each other until then.

T1021 text and logic: RETURN (small)
Truth tables, MLT-010 to 017 and 026 to 028: worked out again, right.
- MLT-029 (X"F4", X"F5"): "no page tells it" is wrong. The key says every routine returns a value, 0 is success, and it goes to RETURN-CODE without RETURNING (prcblr 17.3 SE 2.0). Expect 0, or cite the key and say why it does not decide.
- MLT-023: cite the same key, and "if the length is a literal and there is no RETURNING clause" (prcblr, 0E), which allows for RETURNING on logic routines.
- MLT-007: split it (byte above 127; Shift_JIS second byte; half-width katakana; UTF-8). It needs a code, and refuses at the CALL before the string changes, only if such a byte is within the length. ED 7.0 has PC_WIN_SET_CHARSET (ANSI or OEM, Windows only) for these routines: cite it.
- MLT-006: "folded by the locale" cannot be checked. prnals says only "correctly": `unsettled`.
- MLT-022: SE 4.0 SP2 and 0E say the same; add them.
- Missing: length `X(8) COMP-5` in 64-bit programs (53, 1E); length passed BY REFERENCE by mistake; CBL_NOT with 2 of 4 bytes; target BY CONTENT or a literal; `x"f4"` in lower case; CHARSET"EBCDIC", under which text (13) and byte-stream (04) routines are not supported.

T1022 byte streams: RETURN
- **MLB-003/004 and your decision:** 1O gives CREATE access-mode 1, 2, 3, plus 64, as COBOL for UNIX 5.0 does. "Must be 0" is only in the older chapters. So 1 and 3 must run too, not only 0 and 2.
- **MLB-022 and your decision:** I would expect 12592 (1/0), not "not known". RETURN-CODE is always the ANSI'74 status (fhbyte, 04), 10 is end of file (fhscod SE 2.0), and only for a `.lbr` file is "the end-of-file status not returned" (fhbyte, 3K). The buffer stays untold. MLB-021 (partial read) stays open as you decided. The evidence misquotes that sentence.
- **MLB-008, 037:** file not found is 9/013 = 14605. 7J shows it for CBL_DELETE_FILE and has the same rule for CBL_OPEN_FILE. 3/5 is ANSI'85 only (fhscod) and must leave MLB-037.
- MLB-009: settled by 3G and 1O: 64 is added, 67 is read/write over 4 GB. MLB-026: the offset limit falls away then.
- MLB-024, writing: settled by 57, without a platform: 0 cuts or extends the file to file-offset. MLB-025: 3K and 57 have no 65535 limit.
- MLB-014: cite 3G (double quotation marks). Handle: `X(4) COMP-5` in ED 7.0, `X(4)` before.
- MLB-036: the printed program cannot copy, in any edition. The comparisons print "=" where the logic needs ">": the first get-byte takes in-buff(4097:1) of 4096. Say which signs are completed. Run it with 0, 4096 and 5000 bytes: with ">", 4096 begins a read exactly at the end.
- MLB-034 (-1) cannot be provoked: a known limit, not `no-test`.
- MLB-044/045: locks are not in the brief. Decide in or out; if out, T1020 refuses them. GET and TEST are not supported in JVM COBOL (2K, 4H).
- Missing: the "not known" RETURN-CODE at STOP RUN (exit status), at EXIT PROGRAM to a caller, and overwritten by the next CALL; a denied second open (status, handle unchanged); handle used in a called program and after CANCEL; write on a mode 1 handle, read on a mode 2 handle; a file in a `.lbr`; CLOSE releases locks (1K); lock held by another run.

T1023 files: RETURN
- **MLF-017, 034, 035:** 7J has CBL_DELETE_FILE of a missing file: 9/013 = 14605. It applies the ANSI'74-or-9/nnn rule to CHECK, COPY, DELETE, RENAME and the four DIR routines, so a manual replaces the forum post.
- **MLF-053:** as printed, `environ` is "dos" and expects `A:\DIR\FILE.CBL`; say that the test sets "unix". In SE 2.0 the last field is one byte, so the group has 23 bytes while param-length is 24: add a row that the byte behind it is not overwritten, or that it is refused.
- **MLF-047:** SE 2.0 and 2S say a backslash is inserted; OC 4.1 says a slash on UNIX, and the example shows it. Cite the contradiction and why "/" wins.
- **MLF-002:** 1I says "last modified" in its first sentence and "created" under On Exit. Cite both. The decision holds.
- MLF-038: 4 is a conclusion from the introduction of OC 4.1, no page prints it: mark it `ours:`.
- MLF-061 needs `.lbr` files: write the refusal ("not yet") as its own row.
- MLF-063: enter your decision. MLF-029: "a space or x"00"" cannot fail; choose one as `ours:`.
- MLF-004: the example needs cblproto.cpy, which we do not have. MLF-013: chmod does not stop root on a test machine.
- Missing, GET_CURRENT_DIR: flags not 0 gives 129; the quotes count in the size (2C).
- Missing, LOCATE: bit 7 of user-mode = null-terminated, 3 and bits 2 to 6 reserved, names with spaces in quotes (2T); status 4 and 255; user-mode 1 or 2 without a variable; `environment` of `--input` lacking the variable.
- Missing, JOIN and SPLIT: flag2 bit 2 set by split and read by join; join-buffer the same as split-buffer; empty path or basename; "\" and ":" on Linux; first-component-length 0 without a folder.
- Missing, others: x"00" behind a file name (only path names have it); READ_DIR of a path over 255 bytes; COPY to a missing folder; DELETE_DIR of the current folder; symbolic links.

Rows to add in each table
- Name in lower case (the key wants upper case, but a vendor example, HRCLRHCALL3J, calls "cbl_thread_prog_lock"), in an item, with trailing spaces; a user's program of the same name.
- ON EXCEPTION and NOT ON EXCEPTION when the routine fails: the CALL itself succeeded.
- RETURN-CODE 7 before, 0 after a success; with RETURNING, RETURN-CODE stays; call-convention bit 2 leaves RETURN-CODE unchanged (18).
- Too few, too many or OMITTED parameters; an item too short or of another type (X(4) as file-offset, DISPLAY as COMP-X).
- File name as a literal without a trailing space (7J does it), filling its item, all spaces, in a group, reference-modified, in LINKAGE.
- Shift_JIS name whose second byte is X"5C"; the same name from a UTF-8 source.
- The same output, RETURN-CODE and files in run, compiled and Java; each `unsettled` row with its code, at the default and at another level.

### Decisions on the review (PM, 2026-12-29)

- The later page wins: CBL_CREATE_FILE runs with access-mode 1, 2, 3 and those plus 64; 0 runs too, as the older pages ask for it.
- A read that begins at or behind the end: RETURN-CODE 12592 (1/0); the buffer is left. A partial read gives the bytes there; its RETURN-CODE is a registered point.
- Byte locks (CBL_GET_RECORD_LOCK and the like) are out; T1020 tells them.
- All three groups: a routine takes the file name as it is written, after the mapping of file names. With `--input`, a file not named there is an error unless `other-files = "environment"`; without `--input` it is the file of the system.

### Redone after review 1 (manual-researcher, 2026-12-29)

- Commit 940fc4ee3: 74 rows, 19 unsettled, by HRCLRHCALL of ED 7.0 and the same pages of VC 12.0 (no difference in what the routines do). Pages mirrored in 2fe904e94.
- MLB-034 (flush gives -1) is gone from the table, a known limit in the page.
- MLB-036: four comparisons need ">"; with it 0, 4096 and 5000 bytes come out right (worked out by hand, not run).
- To decide: `RETURN-CODE` needs a state "not 0, number not told" besides "not told" (`design/mf-library-byte-streams.md`, Data and states), so that `IF RETURN-CODE NOT = 0` runs after a write on a handle for reading.

### PM decision, 2026-12-29 (researcher)

RETURN-CODE may have the state "not 0, number not told": a comparison with 0 runs, a look at the number is the point (as the unknown contents of T0909). With `--input`, CBL_CREATE_DIR, CBL_DELETE_DIR and CBL_CHANGE_DIR are refused unless `other-files = "environment"`.

## Review 2 of the table (2026-12-29, RETURN, small)

Text: last review in the file of T1021, points 1 and 7 to 10. PM: MLF-012 is run (0, replaced) as `ours:` with fhdire (OC 4.1) and mgcblr (SE 4.0 SP2); a read-only target gives 9/37. After the corrections the table needs no third look.

- 2026-12-29 08:41 (manual-researcher), after review 2: MLB-024, 026, 030, 036, 053, 065 corrected, MLB-076 added (75 rows, 19 unsettled). Count 0 extends at every level, new bytes x"00" as ours; only a write behind the end (030) is still refused by default. Commit 363142450.

## Review 3 (RETURN)

Review of T1022 and T1023, by reading only. I compiled nothing and ran neither patch; what I tried with other tools is marked.

**T1022: RETURN (small). T1023: RETURN.**

The core is sound:
- Path after CBL_CHANGE_DIR: the folder of the process never changes. OPEN, the routines, Filename and commands started by OPEN all use the state of the run, and paths of `--input` stay where they are.
- COPY replaces an existing target. RENAME onto an existing name, wildcards in names of files, a copy onto itself (also by hard link) and files open in this run are refused before anything changes.
- DELETE_DIR removes only empty folders.
- ON EXCEPTION, RETURNING and the marks on the status agree in run, compiled and Java, as far as reading shows.
- I found no compile error in the parts I read.

Paths below are under /home/demo/Workspaces/koopa-rs-t1023-library-files.

**Confirmed by reading**
1. **Both: Java changes a file where run changes nothing.** `Path.of` drops a trailing "/" (crates/cobaltite-java/src/CobolWholeFiles.java:150, CobolByteFiles.java `open`).
   - `CBL_DELETE_FILE using "a.dat/"`: Java deletes a.dat. In run, lstat gives "Not a directory", so 9/009 and the file stays. The same for COPY onto "a.dat/", and CBL_CREATE_FILE "a.dat/" empties the file in Java.
   - "link/" to a folder: Java deletes the link, run says it is a folder.
   - Tried: Java 17 deletes the file through such a path. The older binary of main gives status 30 for OPEN of "a.dat/", so run keeps the slash.
   - Needs a row for each routine that takes a file name, in three ways.
2. **Both: changes of a killed run in `.cobaltite-records` are lost without a word.** COBOL OPEN applies or refuses them (one_path.rs:410, keyed.rs:1343). whole_files.rs, byte_files.rs and the two Java classes never look at the side file.
   - COPY copies the old data. RENAME leaves the changes behind under the old name. DELETE leaves a side file which then blocks a new file of that name. CBL_READ_FILE gives old bytes, CBL_WRITE_FILE makes the changes unusable.
   - Refuse as OPEN does, before the change, with a test in three ways.
3. **T1023: RENAME moves a file to another folder.** whole_files.rs:229 and CobolWholeFiles.java:327 compare folders only if the old name has one, so `"a.dat"` to `"sub/b.dat"` runs.
   - HRCLRHCALL3R: without a path "the current directory is assumed", and the new name must have the same one. The guide, UCA060 and the design say "into another folder" is refused.
   - mlf-020 tests only the other direction ("./a.dat" to "b.dat"), and mlf-080 (`a` to "no/b.dat", 14601) rests on the gap. Refuse it, or register and tell it; then correct MLF-080.
4. **Both: `VERSION` stays 41** (crates/cobaltite-native/src/meta.rs:12), as on cc1a57c89. `cbl_library_call` has a new argument, and `ProgramMeta` and `LibraryMeta` have new fields. postcard does not name fields, so `serde(default)` does not help an older program.
5. **T1023: the design contradicts the code.** design/mf-library-files.md, Known limits: a relative path in a variable which names a configuration file counts from the first folder. But files.rs:3364 reads mfextmap.dat (MFEXTMAP, COBDIR, or none) through `current_folder::at`, so after CBL_CHANGE_DIR OPEN looks for it in the new folder. Decide which, with a test, and see that Java does the same.

**Missing evidence, tests and docs**
6. **Both: the web search was made without a browser** (docs/evidence/micro-focus.md, both sections say so). UCA051 to UCA065 need the full search before they are registered, as in T0990.
7. **T1023: a file which another run has open** is refused without a point code (`ELSEWHERE`, whole_files.rs:34). The lock is exclusive for the source of a COPY too (line 156), so copying a file which another run only reads stops the run. A shared lock is enough for the source; test it with a holder that has INPUT, as two_runs.rs has only I-O. Register the rest, or say why it is no point.
8. **T1023: wildcards in names of folders** are not looked at: `CBL_CREATE_DIR "x*"` makes a folder "x*". Pages 1N, 1R and 1H have no sentence on it. Add a row with the decision.
9. **T1023: a copy which fails half way** (full disk) has already emptied the old target, and a partial file stays. The /dev/full test cannot show it. Tell it in the guide and add a row.
10. **T1022: the guide row on files which really change** (docs/using/library-routines.md:141, zh:143, ja) names only delete, rename, copy and folders. With ON EXCEPTION, CBL_CREATE_FILE now empties an existing file and CBL_WRITE_FILE changes one. Add both.

**Doubt**
- On Windows, `folder` in both library.rs gives None for a name which is not UTF-8. The user is then told that `--input` names no folder.

**Docs:** no task ids, history wording or CJK spacing faults in the added lines. I did not compare zh and ja sentence by sentence.

**Still to run:** everything. That is compile and warnings, `Unspecified.java` made anew (it has no UCA051 to UCA065 yet), library_cases in three ways, library_files, library_byte_files, two_runs, manual_pages, precheck.

**Proposed lines for cases.md**
- "A name of a file with a separator at its end, and a link to a folder with one: Java drops it, the system does not."
- "A routine that copies, renames, deletes or reads a data file by its bytes: what about the side file with changes of a killed run?"

### Web search for UCA051 to UCA056 (manual-researcher, 2026-12-29)

No point is closed. UCA053 and UCA052 get a better basis for their values; the others stay as they are. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

- **UCA053** (numbers of failures): a knowledge-base article of the vendor (D. Sacre, 2013, "Error codes delivered by CBL_ routines", https://community.rocketsoftware.com/rocket-net-express-server-express-30/error-codes-delivered-by-cbl-routines-22724) lists the byte-stream routines and "most of the codes". Its texts fit the value `run-time-error`: 9/034 "Incorrect mode or file descriptor", 9/142 "File not open - cannot be closed", 9/037 "File access denied", 9/021 "File is a directory", 9/009 "Directory not found", 9/104 "Null file name used in a file operation".
  - It stays a point: the article does not say which routine gives which number in which case.
  - No right to the file has two candidates, 9/037 and 9/035 "Attempt to access a file with incorrect permission". The text of `why` should name both.
  - The evidence of the joined tree says of post 22724 that it adds nothing. For UCA053 and UCA057 it does; that sentence needs a correction.
- **UCA052** (buffer with flags 128): `as-before` has two hints. In article 18676 of the same community the program had "no data returned in the input buffer" with flags 128 and return code 0. ACUCOBOL-GT 8.1.3, Appendices, I-28, has "the file is not read" for 128, but that is another product. No Micro Focus COBOL page says it.
- **UCA051** (read over the end): silent. The article on 12592 (22852) explains the number only, "no next logical record exists". The vendor's sample in post 12161 reads exactly the size of the file.
- **UCA054** (write behind the end): silent. The pages of other systems which say that the bytes are zero are no evidence here.
- **UCA055, UCA056**: silent. The chapter in the help of Microsoft COBOL (https://dos-help.soulsphere.org/cobol1.hlp/), which has the routines of Micro Focus, has the same values and no word on others.

## Review 4 (PASS)

Second round on join-library-295 (index on f8c6d4dc7). **T1022, T1023 and T1042 with T1112: PASS. T1052: RETURN, guide text only.** I read the diff; nothing of this branch was compiled or run. The passes depend on the tables, `library_files`, `library_byte_files` and `two_runs` being green.

**T1022: PASS. T1023: PASS**
I found no path in run or Java that deletes, empties or overwrites a user's file against the pages or the guide. Points of the last review:
- **"a.dat/":** run and Java both give 9/009 and change nothing; "link/" counts as the folder. Tested in three ways, also after CBL_CHANGE_DIR.
- **Changes left by a killed run:** CHECK, COPY (both files), DELETE, RENAME, OPEN and CREATE look at the side file before the change. `two_runs` covers pending, later version, broken and differing, with the file there and missing. The side file is removed only if the lock is held alone and the data has everything.
- **RENAME:** another folder, or a folder in only one name, is UCA060 before anything. An existing target, or a name of the same file, is refused.
- **Files in use:** a file open in this run is refused. One that another run has open is UCA060, except as a COPY source beside readers.
- **Byte CREATE:** it empties the file only after the deny-modes, the lock and the side file are checked.
- **Also answered:** wildcards in folder names, the half copy, the MFEXTMAP folder, the web search with a browser, the guide row for CREATE and WRITE. VERSION is 46.

Do at the join:
1. **T0952 (d8d8c5a37) is not in this base; it makes an unreadable side file a refusal.** `left_beside` (`crates/cobaltite-runtime/src/one_path.rs`) and `leftBeside` (`CobolFile.java`) must ask `unreadable_text` / `unreadable` first.
   - Otherwise CBL_DELETE_FILE or CBL_COPY_FILE passes silently over another user's side file with mode 600, and its changes are lost.
   - It will still compile without this, so add a row and a test.
2. **VERSION:** other patches of the batch use 46, 47 and 48. Take the highest plus 1.

Notes, not holding up:
- UCA060 for a file of another run (`ELSEWHERE`) is tested only at the default level. Add one `unguaranteed` case to `whole_files_in_two_runs_…`.
- `docs/using/library-routines.md` (en, zh, ja): the remedy "open the file I-O and close it" fits only pending changes, not a side file that is broken, of a later version or for other data.
- `docs/evidence/micro-focus.md` says that post 22724 "adds nothing", and near line 2352 that it is the basis of `run-time-error`. Remove the first.
- `byte_files.rs`: the comment "Whether a folder of the path is a library" now stands above `names_a_folder`; it belongs to `is_in_library`.

**T1042 with T1112: PASS**
- The second `$set` is gone.
- A constant X"91" is the number, also beside a program j.
- An item looks first for a program, entry or answer j, then for an answer to the number; otherwise the run ends, also with ON EXCEPTION. Run and compiled read the same, and Java refuses EBCDIC data.
- LIB-149 to 162 have tests. `check` tells the item and the constant. The guide row has who, old, new and what to do.

**T1052: RETURN (guide only, en, zh, ja)**
UTP032 and UTP034 are right: value `as-in-spp`, tested at the default, `measured` and `unguaranteed`, and the guide says that earlier builds ran them. Two other new refusals, which no level accepts, stop programs that ran before, and `docs/using/input/README.md` does not say so:
1. **UTP025, TXOPEN in an MHP outside a transaction** (main program after `CBLDCRPC('OPEN    ')`). The base gives TX-OK. The guide only adds "or in an MHP". My review 2 table had it, but I did not ask for the sentence.
2. **UTP033, TXINFORM in a branch after another branch called TXROLLBACK** (PCBL0183, PCBL0185; `STATEPGM` in `xopen/mod.rs`). The base gives status 1 with TRANSACTION-STATE 0, or 2 where the branch itself called the one which rolled back. Missed before.

Correction: say for each what it gave before and what to do.
- UTP025: probably leave TXOPEN out in an MHP; its transaction ends with `CBLDCMCF`.
- UTP033: ask TXINFORM in the client which began the transaction.

The existing tests already reach both places. No code change is needed.

**Lines for `.claude/ledger/found.md`** (I did not write them)
`| A | 2026-12-29 | Java, CobolFile OPEN | OPEN OUTPUT of "a.dat/" empties a.dat, status 00; run gives 30 and leaves it (tried with the build of main, Java 17): Path drops the separator | - | review T1022 |`
`| B | 2026-12-29 | run_records.rs side_state, CobolFile.sideState | a side file which cannot be read counts as none, so changes of a killed run are passed over; T0952 (d8d8c5a37) corrects OPEN | - | T1022 |`

**Proposed lines for `cases.md`**
- "A new refusal which no level accepts: does the guide say that the program ran before, and what it gave?"
- "A state of a file which another patch of the batch adds (unreadable side file): does each new reader of that state ask it too?"

## Review 5 (PASS)

Second round on join-library-295 (index on f8c6d4dc7). **T1022, T1023 and T1042 with T1112: PASS. T1052: RETURN, guide text only.** I read the diff; nothing of this branch was compiled or run. The passes depend on the tables, `library_files`, `library_byte_files` and `two_runs` being green.

**T1022: PASS. T1023: PASS**
I found no path in run or Java that deletes, empties or overwrites a user's file against the pages or the guide. Points of the last review:
- **"a.dat/":** run and Java both give 9/009 and change nothing; "link/" counts as the folder. Tested in three ways, also after CBL_CHANGE_DIR.
- **Changes left by a killed run:** CHECK, COPY (both files), DELETE, RENAME, OPEN and CREATE look at the side file before the change. `two_runs` covers pending, later version, broken and differing, with the file there and missing. The side file is removed only if the lock is held alone and the data has everything.
- **RENAME:** another folder, or a folder in only one name, is UCA060 before anything. An existing target, or a name of the same file, is refused.
- **Files in use:** a file open in this run is refused. One that another run has open is UCA060, except as a COPY source beside readers.
- **Byte CREATE:** it empties the file only after the deny-modes, the lock and the side file are checked.
- **Also answered:** wildcards in folder names, the half copy, the MFEXTMAP folder, the web search with a browser, the guide row for CREATE and WRITE. VERSION is 46.

Do at the join:
1. **T0952 (d8d8c5a37) is not in this base; it makes an unreadable side file a refusal.** `left_beside` (`crates/cobaltite-runtime/src/one_path.rs`) and `leftBeside` (`CobolFile.java`) must ask `unreadable_text` / `unreadable` first.
   - Otherwise CBL_DELETE_FILE or CBL_COPY_FILE passes silently over another user's side file with mode 600, and its changes are lost.
   - It will still compile without this, so add a row and a test.
2. **VERSION:** other patches of the batch use 46, 47 and 48. Take the highest plus 1.

Notes, not holding up:
- UCA060 for a file of another run (`ELSEWHERE`) is tested only at the default level. Add one `unguaranteed` case to `whole_files_in_two_runs_…`.
- `docs/using/library-routines.md` (en, zh, ja): the remedy "open the file I-O and close it" fits only pending changes, not a side file that is broken, of a later version or for other data.
- `docs/evidence/micro-focus.md` says that post 22724 "adds nothing", and near line 2352 that it is the basis of `run-time-error`. Remove the first.
- `byte_files.rs`: the comment "Whether a folder of the path is a library" now stands above `names_a_folder`; it belongs to `is_in_library`.

**T1042 with T1112: PASS**
- The second `$set` is gone.
- A constant X"91" is the number, also beside a program j.
- An item looks first for a program, entry or answer j, then for an answer to the number; otherwise the run ends, also with ON EXCEPTION. Run and compiled read the same, and Java refuses EBCDIC data.
- LIB-149 to 162 have tests. `check` tells the item and the constant. The guide row has who, old, new and what to do.

**T1052: RETURN (guide only, en, zh, ja)**
UTP032 and UTP034 are right: value `as-in-spp`, tested at the default, `measured` and `unguaranteed`, and the guide says that earlier builds ran them. Two other new refusals, which no level accepts, stop programs that ran before, and `docs/using/input/README.md` does not say so:
1. **UTP025, TXOPEN in an MHP outside a transaction** (main program after `CBLDCRPC('OPEN    ')`). The base gives TX-OK. The guide only adds "or in an MHP". My review 2 table had it, but I did not ask for the sentence.
2. **UTP033, TXINFORM in a branch after another branch called TXROLLBACK** (PCBL0183, PCBL0185; `STATEPGM` in `xopen/mod.rs`). The base gives status 1 with TRANSACTION-STATE 0, or 2 where the branch itself called the one which rolled back. Missed before.

Correction: say for each what it gave before and what to do.
- UTP025: probably leave TXOPEN out in an MHP; its transaction ends with `CBLDCMCF`.
- UTP033: ask TXINFORM in the client which began the transaction.

The existing tests already reach both places. No code change is needed.

**Lines for `.claude/ledger/found.md`** (I did not write them)
`| A | 2026-12-29 | Java, CobolFile OPEN | OPEN OUTPUT of "a.dat/" empties a.dat, status 00; run gives 30 and leaves it (tried with the build of main, Java 17): Path drops the separator | - | review T1022 |`
`| B | 2026-12-29 | run_records.rs side_state, CobolFile.sideState | a side file which cannot be read counts as none, so changes of a killed run are passed over; T0952 (d8d8c5a37) corrects OPEN | - | T1022 |`

**Proposed lines for `cases.md`**
- "A new refusal which no level accepts: does the guide say that the program ran before, and what it gave?"
- "A state of a file which another patch of the batch adds (unreadable side file): does each new reader of that state ask it too?"
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
