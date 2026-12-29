---
id: T1023
title: Micro Focus library: files and folders
short: MF 库例程：文件与目录
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1023-library-files
branch: t1023-library-files
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java]
progress: 100
commits: [0a9e6f601]
batch: 295
---

## Brief

CBL_CHECK_FILE_EXIST, CBL_COPY_FILE, CBL_DELETE_FILE, CBL_RENAME_FILE, CBL_CREATE_DIR, CBL_DELETE_DIR, CBL_CHANGE_DIR, CBL_READ_DIR, CBL_SPLIT_FILENAME, CBL_JOIN_FILENAME, CBL_LOCATE_FILE. Research, case table, then run, compiled and Java; data flow; compatibility tables.

## Log

- 2026-12-29 11:29 runtime-engineer: worktree from cc1a57c89 with the patch of T1022 in the index, so `git diff` shows T1023 alone; code only, no machine.

## Time

- 2026-12-29 12:28 → 13:18 runtime-engineer: joined tree on the pool, returns, one commit (time shared, counted in T1022)
- 2026-12-29 11:29 → 11:55 runtime-engineer (code, tests, docs; nothing built)
- 2026-12-29 12:09 → 12:28 runtime-engineer (with T1022: returns, web search, join; nothing built)

## Result

- 2026-12-29 13:18: the routines are in 0a9e6f601. The first run found and corrected in Java: CBL_COPY_FILE of a file whose size the system tells as 0 (/proc) copied nothing with status 0; an item called SIZE, ADDRESS or ROOM in a group did not compile. OPEN of "a.dat/" gives 30 in Java as in run (FILES-484, 485). Changes which cannot be read stop each routine (MLF-105).
- `$IF` with a constant of level 78 takes the lines of `$ELSE` without a word (tried with the binary of main of 29 December, 00:53): the example HRCLRHCALL0B depends on it, the test uses `$SET CONSTANT`. T1066 has conditional compilation.
- Tree ../koopa-rs-join-library-295, branch join-library-295, base f8c6d4dc7. Precheck ok; tests of the changed crates and tables 100 % passed; three_ways and the whole workspace not run.
Written in full (run, compiled, Java, 153 cases, 12 tests of their own, one of two runs, docs in three languages, design); uncommitted, never compiled. Points UCA057 to UCA065. The folder of the process never changes: a state of the run is put before relative paths (design/mf-library-files.md). A copy: ~/.cobaltite/patches/batch295/t1023-untested.patch, on top of that of T1022.
- 2026-12-29, return written, NOT COMPILED OR TESTED: `/home/demo/Workspaces/koopa-rs-join-library-295` (branch join-library-295 on f8c6d4dc7, uncommitted), patch `~/.cobaltite/patches/batch295/join-library-295-untested.patch`. MLF-101 to 104 are new, MLF-010, 018, 020 and 080 changed: "a.dat/", changes left beside a file, a folder in only one name of a rename, wildcards in names of folders (UCA060), a copy beside readers, a half copy, the folder of MFEXTMAP. A file of another run is now UCA060.

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-files.tsv` (64, 15 unsettled), page `design/mf-library-files.md`, evidence `#mf-library-files`; commit 8cc73e68c in `t0997-mf-research`. CBL_GET_CURRENT_DIR is included. To decide: an existing target of COPY and RENAME, the status of failures (only 9/37 is told), CBL_CHANGE_DIR against the folder rules of run.

### Decisions (PM, 2026-12-29)

CBL_CHANGE_DIR changes the current folder of the run, for the files and routines after it; a target outside the folders which run may use is refused.

## Review 1 (RETURN)

Reviewed with T1022: the text and the decisions are in tasks/T1022-*.md.

- 2026-12-29 (manual-researcher), after review 1: table redone, 99 rows, 26 unsettled; commit 3cffb26ed. To decide: MLF-063, with `--input` the routines which make, remove or change folders are refused unless `other-files = "environment"`, as `files` names no folders (this replaces "a target outside the folders of run"). CBL_READ_DIR has no page after fhdire; 7J only names it.

### PM decision, 2026-12-29 (researcher)

RETURN-CODE may have the state "not 0, number not told": a comparison with 0 runs, a look at the number is the point (as the unknown contents of T0909). With `--input`, CBL_CREATE_DIR, CBL_DELETE_DIR and CBL_CHANGE_DIR are refused unless `other-files = "environment"`.

## Review 2 of the table (2026-12-29, RETURN, small)

Text: last review in the file of T1021, points 1 and 7 to 10. PM: MLF-012 is run (0, replaced) as `ours:` with fhdire (OC 4.1) and mgcblr (SE 4.0 SP2); a read-only target gives 9/37. After the corrections the table needs no third look.

- 2026-12-29 08:41 (manual-researcher), after review 2: MLF-012, 074, 088 corrected, MLF-100 added (100 rows, 24 unsettled). A copy replaces a target which exists; join puts no quotation marks around its result. Commit 363142450.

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

### Web search for UCA057 to UCA065 (manual-researcher, 2026-12-29)

No point is closed. UCA057 and UCA065 get a better basis; the others are silent. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

- **UCA057** (numbers of failures): the knowledge-base article of the vendor (D. Sacre, 2013, https://community.rocketsoftware.com/rocket-net-express-server-express-30/error-codes-delivered-by-cbl-routines-22724) lists the routines for files and folders and has 9/009 "Directory not found", 9/037 "File access denied" (beside 9/035 "Attempt to access a file with incorrect permission"), 9/021 "File is a directory", 9/007 "Disk space exhausted" and 9/104 "Null file name used in a file operation". They fit `run-time-error`. It does not say which routine gives which.
- **UCA058** (folder exists, not empty): the same list has 9/036 "File already exists", without a word on folders, and no entry for a folder which exists or is not empty. It is "most of" the codes only. 9/036 for a folder would be an inference; the refusal at every level stays right. Other products have numbers of their own and are no evidence.
- **UCA059** (details of a missing file): `persist.cbl` of Personal COBOL 1.1, lines 212 to 220, fills the details with low-values, calls, and takes `file-date = zero` for "not there". This fits `as-before`, and zeros written by the routine too.
- **UCA060, UCA061**: silent. An article on `CBL_COPY_FILE` in the results has 14791 (9/199) for an unexpected error of the system; it was not opened.
- **UCA062** (`/file.ext`): silent. The help of Microsoft COBOL (https://dos-help.soulsphere.org/cobol1.hlp/), with the routines of Micro Focus, counts "any following colon" in the length of the device and says nothing of a separator alone.
- **UCA063, UCA064**: silent. That help is for DOS: a colon is added to "a valid drive letter".
- **UCA065** (group of 23 bytes): the last item has two bytes in the syntax of that help and in both groups of `persist.cbl` (lines 136 to 164), and "the normal value for param-length is 24". So the one byte in the example of `fhdire` (Server Express 2.0) looks like a misprint. What the routine does with 23 is still not told.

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
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
