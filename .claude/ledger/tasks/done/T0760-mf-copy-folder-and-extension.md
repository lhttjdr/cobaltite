---
id: T0760
title: Micro Focus - COPY "SUB/BOOK.cpy" (folder and extension in the text-name) seems not to be found
state: merged
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.6
actual_min: 43
progress: 100
depends: [T0703]
commits: [5d46b222a, 5c9107a1c]
---

## Brief

Found by reading in T0703. HHBUCHCOMP0D allows such names. First prove it with a test; then fix for / and \\, literal and with OF library, with COPYEXT, on every platform.

## Time

- 2026-12-26 20:24 → 20:26 (2 min) runtime-engineer
- 2026-12-26 20:35 → 20:40 (5 min) runtime-engineer
- 2026-12-26 20:57 → 21:18 (21 min) runtime-engineer, with the corrections of T0761
- 2026-12-27 00:45 → 01:25 (15 min, share of a session of 40) runtime-engineer

## Log

- 2026-12-26 20:24 pm: created from the report of T0703.
- 2026-12-26 20:40 runtime-engineer: coded, needs EC2. Nothing compiled or run, so the defect is shown by reading only: locate_from gave a name with an extension to by_name_in, which compares the whole text with the names of files in a folder. The new test covers it.
- 2026-12-26 21:18 runtime-engineer: after the review; coded, needs EC2. Nothing compiled or run. cycomp of Object COBOL 4.1, Server Express 1.0, 2.0, 2.0.11 SP1, 2.2 SP1 and 5.0 found in the Wayback Machine: it settles the middle versions, so no registered point and UFI031 is free again.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

- Micro Focus: a name with a folder is found with its extension, or by COPYEXT without one, as a literal and under a library, for unix, windows and no platform. `/` parts folders everywhere, `\` on Windows only.
- Also a defect: the period of a folder was taken for an extension, so `COPY "../copy/BOOK"` was not found.
- From Object COBOL 4.1 on it is looked for only in that folder (cycomp of Object COBOL 4.1 and Server Express 1.0 to 5.0: "only looks for the file in the directory specified in the COPY filename", COBCPY has no effect; HHBUCHCOMP0D, all 28 editions). Before it (MF:3.2, MF:1 to MF:9) then in COBCPY and the copybook paths (HP system-reference-1-45); where these two have different files it is refused. Net Express has no page and follows its neighbours. MF:10 stands for Object COBOL 4.1. In every version it is looked for from the current folder of the compiler or that of the main source program (cycomp 6.6).

- FOLDCOPYNAME and FOLDCALLNAME without a value, or with another than UPPER or LOWER, are refused (the syntax of HRCDRHCDIR3G and 3F, and cyadir from Object COBOL 4.1 on, has no form without). The message of a missing copybook names FOLDCOPYNAME"LOWER".
- The missing tests 1 to 9 of T0768; root README.md, zh and ja: GnuCOBOL looks in the current folder.

Programs which ran and are now refused: `FOLDCOPYNAME` without a value or with a wrong one; from Object COBOL 4.1 on `COPY "SUB/BOOK"` without an extension which only a copybook path or COBCPY has (the message names the file); one of which the current folder and that of the program have different files; `\` without a platform.

Patch: patches/T0760.patch, on top of patches/T0703.patch (tree a4ddd8f6 to 97c2d4ac).

Tests to run: -p cobaltite-cobol, -p cobaltite-parser --test issues (new: micro_focus_copybook_names_with_folders_hhbuchcomp0d, micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d), -p cobaltite-backend, -p cobaltite-cli --test copybooks (four new; one needs clang, grep Skipped), -p cobaltite-rules (--lib, --test mf_directives, --test manual_pages), -p cobaltite-grammars, -p cobaltite-interp --test micro_focus.
Before the commit, on EC2: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump`, copy tests/options_dump/hashes.tsv back; only rows of FOLDCALLNAME and FOLDCOPYNAME may differ, two are new. Without it options_do_what_they_did fails.
The six cycomp.htm are in reference/micro-focus/ of the main folder (not in git; rows and checksums in the patch), not yet in S3.
 Windows: parser.issues, cli.copybooks.

Open:

- The other dialects whose names are not compared by the platform (Fujitsu, Hitachi, ISO and so on) use by_name_in too, so by reading they do not find `COPY "SUB/BOOK.cpy"` either. Needs their pages.
- A name which ends with a period (`COPY "BOOK."`): HRCDRHCDIR27 tries the list of COPYEXT, cycomp 6.6 of Server Express takes the extension as blank; Cobaltite adds the extension after the period. Not changed.

### Review

2026-12-26 20:53 reviewer: **RETURN** on patches/T0760.patch (by reading, nothing compiled or run). Names with a folder and extension, the period of a folder and `\` are right. The refusal of what only COBCPY or a copybook path has is right for the versions with a page, but it is applied to all versions, and an older page says the opposite.

Pages for "only in that folder":

- HHBUCHCOMP0D, every Japanese edition of 2.1 to 11.0 in reference/, 2.3 Update 2 too: 正規の長いファイル名 (パスやディレクトリが含まれるファイル名) の場合、コンパイラは該当のディレクトリのみを検索します.
- Server Express 4.0 SP2, UNIX: 6.6.1, 6.6.2 (COBCPY は、修飾された COPY ファイル名を指定した場合は無効), and the FAQ SX03005. 6.6 defines such a name as one with a path relative to the current directory.

Page against it, not in the patch or its docs:

- COBOL for UNIX, HP MPE/iX 5.0, system-reference-1-45, "Copy Path-name": "The Compiler can be directed to look in additional directories for the text-name or external-file-name-literal if one of these cannot be found in the specified location (library-name, library-name-literal **or a path-name incorporated in the file-name**). You can set the environment variable COBCPY".

To fix:

1. crates/cobaltite-cobol/src/copybooks.rs, in_its_folder: it does not look at the version. Case: MF:3.2, platform unix, COBCPY=/copy, /copy/SUB/BOOK.cbl, `COPY "SUB/BOOK"`: found on main, refused by the patch with pages of later products, though the page of that generation says that COBCPY is searched. Keep the search for the versions which that book covers.
   - From 2.1 on, and for Server Express 4.0 SP2: refuse, as the patch does.
   - Between them (Object COBOL 4.1, Server Express 1.0 to 2.2) I found no page. After the search that is a registered point, not a silent choice of either reading.
   - Whether the copybook paths (-I) count as COBCPY for the old versions is not told either; copy_later has NotKnown for a like case.
   - Tests: MF:3.2 with COBCPY (found), 2.3 Update 2 and no version (refused), and the point at the default and at another level.
2. The new test has no COBCPY at all, only a copybook path, while the message and the docs name both. Add COBCPY.
3. Table 6-1 of cycomp has a row `COPY "dir/f1"` with COBCPY dir1 which looks for dir1/f1, against 6.6.1 and 6.6.2 of the same chapter. The two rules and the FAQ outweigh one row, but the row belongs in docs/evidence, with the HP page. sources.md must say for which versions the rule holds.

No finding: the refusal where the current folder and that of the program have different files (6.6 gives both readings), COPYSEARCH"RM", `\` without a platform, and the split of EitherOf into two searches. Other dialects are not touched.
- 2026-12-26 20:57 pm: review RETURN; three points sent to the author.

## Notes for others

For docs/using/copybooks.md (T0768):

- Message of a missing copybook: `Missing copybook custrec; looked for as CUSTREC, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default (HRLHLHCOMP02). For files in lower case set FOLDCOPYNAME"LOWER"; or write the name in quotation marks, in the letters of the file`
- Name with a folder: `only … is there, which is not taken: a name with a folder is looked for only in that folder, not in the copybook paths or COBCPY (HHBUCHCOMP0D of 2.1 to 11.0; "Search Sequence" in cycomp of Object COBOL 4.1 and Server Express)`
- "For versions before 2.1 see the details" becomes: before Object COBOL 4.1 (MF:3.2, MF:1 to MF:9) COBCPY and the copybook paths count too, after that folder; from it on they do not.
- "`FOLDCOPYNAME` alone changes nothing" becomes: it is refused, `not supported: the option FOLDCOPYNAME, as it needs a value, FOLDCOPYNAME"UPPER" or FOLDCOPYNAME"LOWER" (HRCDRHCDIR3G)`.
- 2026-12-26 21:18 pm: second review started; the choice for -I accepted; UFI031 is free again.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.

### Review, second round

2026-12-27 00:33 reviewer: **PASS** on patches/T0760.patch, tree 97c2d4ac on a4ddd8f6 (by reading, nothing compiled or run; I did not look for later work in the worktree). No wrong result, wrong refusal or missing test found.

- Version limit: cycomp of Object COBOL 4.1 and of Server Express 1.0, 2.0, 2.0.11 SP1, 2.2 SP1 and 5.0 has the sentence "only looks for the file in the directory specified in the COPY filename", and in each COBCPY has no effect on such names; the checksums match SHA256SUMS. for_names_with_folders is true only before OC4.1. The tests take MF:3.2 and MF:9 against 13 later names, on the three platforms, and the CLI test runs with COBCPY.
- The choice for -I is in the docs (sources.md en, zh, ja, and the evidence) and in the message ("where the copybook paths come against COBCPY is not known"); tested with SUB/TWO.cpy. The message calls Server Express 4.0 SP2 "the manual of this version" for MF:3.2 too: older text, not from this patch.
- FOLDCOPYNAME and FOLDCALLNAME without a value: every syntax diagram I could read has "case" and no form without it: cyadir from Object COBOL 4.1 on (read for FOLD-CALL-NAME), rhcdir3f and 3g of 6.0d, HRCDRHCDIR3F and 3G of the Japanese editions 2.1 to 11.0. Limits: COBOL for UNIX (HP, system-reference-2-36) has FOLDCOPYNAME with case "UPPER" or "LOWER", but its diagram is a picture I did not see; for FOLDCALLNAME of that time, and in Net Express, I found only mentions, no syntax. Nothing found has a form without a value. FOLDCALLNAME alone was refused before, without a reason; new for programs is only FOLDCOPYNAME.
- The refusal of FOLDCOPYNAME is tested at the command line, cobaltite.toml, both cobol.dir and $SET, that of FOLDCALLNAME in the list of directives. The missing-copybook message is tested whole. The nine claims of T0768 have tests.

For the round: hashes.tsv must be written anew as the Result says, else options_do_what_they_did fails. The compile part of foldcopyname_of_a_project_in_every_command skips without clang: grep Skipped.

Doubt, not blocking: COPY "SUB/BOOK.cpy" OF LIB is taken under LIB, while cycomp allows a path in the name only "if there is no library-name".
- 2026-12-27 00:33 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### EC2 round, 2026-12-27 00:45 to 01:25

Committed: 5c9107a1c, tree a6c0cb25; patches/T0760.patch is this commit. Test results: T0703, "EC2 round". No change of behaviour after the review. Changed since the review, tests only:

- hashes.tsv written anew: only rows of FOLDCALLNAME and FOLDCOPYNAME differ, two are new.
- copybooks.rs, foldcopyname_of_a_project_in_every_command: the field of a diagnostic in `--json` is `text`, not `message`.
- copybooks.rs, foldcopyname_from_every_place: with `DIALECT"MF"` and `FOLDCOPYNAME"LOWER"` custrec.cpy is not found on UNIX, as `DIALECT"MF"` sets `COPYEXT"cbl,CPY,"` too (HRCDRHCDIRB7). The test has this case, and the one with `COPYEXT"cpy"` after DIALECT, which runs.

For T0768: patches/T0768.patch advises `directives = ['DIALECT"MF"', 'FOLDCOPYNAME"LOWER"']`. For files `.cpy` in lower case on UNIX that is not enough: `COPYEXT"cpy"` has to follow DIALECT as well. The message for a missing copybook does not say so in this case.

The doubt of the review, `COPY "SUB/BOOK.cpy" OF LIB` taken under LIB, is as it was.
- 2026-12-27 01:24 pm: committed, Linux and Windows green, no change after the review.
