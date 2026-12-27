---
id: T0703
title: Windows - 105 failing tests of the GitHub run; find the defects of the product among them, make the run green
state: merged
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.0
actual_min: 126
progress: 100
depends: []
branch: t0703-windows
commits: [5d46b222a, 5c9107a1c]
updated: 2026-12-27 01:25
---

## Brief

The workflow Tests runs the whole suite on windows-latest for each push to main. None of the last 200 runs is green (33 failed, 166 cancelled by the next push); nobody read them. Run 51878155145 (main after batch 280): 3829 passed, 105 failed in 29 binaries; names in data/T0703-windows-failures.txt, log by `gh run view 51878155145 --log-failed`.

Sort them first: a defect of cobaltite on Windows (candidates: file names of coverage are absolute instead of relative, graph keys, settings of the project in lint, names in messages) comes before a test which only expects Unix paths. Tests that need bash, Docker or Linux are skipped on Windows with a reason. Afterwards the merge procedure reads this run after each batch. Split it if the sorting shows more than one task.

## Time

- 2026-12-26 18:38 → 20:12 (94 min) runtime-engineer
- 2026-12-26 20:14 → 20:15 (1 min) runtime-engineer
- 2026-12-26 20:17 → 20:23 (6 min) runtime-engineer
- 2026-12-26 20:32 → 20:35 (3 min) runtime-engineer
- 2026-12-27 00:45 → 01:25 (22 min, share of a session of 40) runtime-engineer

## Log

- 2026-12-26 17:50 pm: created; T0676 waits for this run for the test of its lock on Windows.
- 2026-12-26 17:53 pm: the user allows running programs built on EC2 on this workstation, no compiling. In the next EC2 round set up the cross build (x86_64-pc-windows-gnu, mingw-w64); paths fixed at compile time (CARGO_BIN_EXE_*, CARGO_TARGET_TMPDIR) need a way to be given at run time. Then write the working commands into the skill ec2.
- 2026-12-26 18:54 runtime-engineer: cross build works (win.sh, 1 min per crate set); sorted the 105 by cause: short names of the current folder (product: from_here), names of files in Java when platform = unix on Windows (product), COPY OF library in its case (product), path of cobconfig (product); the rest tests: drive letter in lists of UNIX, columns beyond 72, encoding of the JVM, CR LF, bash, toolchain 1.91.1 on GitHub against 1.100.1 on the box
- 2026-12-26 20:12 runtime-engineer: check for T0676 (529e74716, `two_runs` on Windows 11, NTFS; interpreter and Java, no compiled programs). Alone, `many_runs_at_once_lose_nothing_bkfhfhshafs002` passed 7 of 7 times (each 10 rounds of 9 runs): the rename at CLOSE was not refused, no 30. With other programs beside it, it failed 4 times: 3 for lack of memory, 1 with its output lost, cause not known. `older_versions_look_at_other_runs_...` fails, a gap of the test: `MF:3.2` needs platform unix, else "the file-name mapping of COBOL 3.2 here is that of UNIX". `shared_between_runs_is_refused_...` failed twice (once for lack of memory, once with its output lost) and then passed. The other 10 passed.
- 2026-12-26 20:15 runtime-engineer: blocked, needs EC2. The merge of bb79e92c7 (batch282) into t0703-windows is staged and not committed; nothing of it was compiled. Git merged configuration.rs, CobolFile.java and Cobol.java without conflicts, and what they get from the merge is line for line the change of batch282. No caller of toSystem has the old arguments. The five test files which both sides changed have the union of the fn names. Patch against bb79e92c7: C:/Users/lhttjdr/.cobaltite/patches/T0703.patch. two_runs.rs: the platform for MF:3.2 is unix on each machine (B2433-90044, ch 11, p. 51); on Linux nothing changes.
- 2026-12-26 20:15 runtime-engineer: to run on EC2: cargo check --locked --workspace --tests; cargo +1.91.1 check --locked --workspace; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test mq_mode -p cobaltite-runtime -p cobaltite-java -p cobaltite-interp; for Windows `win.sh t0703-windows build '-p cobaltite-cli --test two_runs'`, then older_versions_look_at_other_runs.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

All 105 are accounted for: 100 pass in Windows programs built on EC2, 4 tests of mq_queue_manager need bash and are ignored on Windows with that reason, and debug_escapes_what_rust_escapes waits for the next GitHub run (it depends on the toolchain).

Defects of cobaltite, fixed:

- Names of files in messages and reports were absolute when the current folder was entered by a short name or in other letters (from_here, now one function in cobaltite-core instead of three copies).
- Java took the rules for names of files from platform, not from the machine: with platform unix it refused Japanese names on Windows.
- COPY x OF lib found a library in other letters on a file system without case, where the case counts.
- $COBDIR/etc/cobconfig was made with a backslash.

Causes in the tests: colon of the drive in lists of UNIX, paths beyond column 72, separators, CR LF, dd_ and DD_ as one variable, encoding of the output of the JVM.

Workflow: the main toolchain is 1.100.1 instead of 1.91.1, that of the build machine: debug_escapes_what_rust_escapes compares the Java table of characters, made with 1.100.1, with what Rust escapes, and that depends on the Unicode version of the toolchain. The oldest Rust the crates declare (1.91) has a step of its own on Linux, `cargo +1.91.1 check --locked --workspace`, with the packages which the desktop application needs. Main after batch 280 compiled with 1.91.1 (run 51878155145); the code since then was not checked with it, and the step has not run yet.

Tests: Linux 3040 passed, 0 failed (cobol, core, runtime, parser, plsql, java, interp, backend, 9 test files of cli, manual_pages); cargo check of the workspace without warnings. Windows: the test programs with the 105, run one by one with a short-named TEMP; the JVM there had the encoding of this machine, not windows-1252, and the current drive was C:.

Not run on Windows: the rest of the suite, and tests which need cargo or LLVM at run time.
- 2026-12-26 20:14 pm: review started on da3b08a5e; author merges batch282, fixes the MF:3.2 case of T0676 on Windows and the check of the declared Rust version, code only.
- 2026-12-26 20:15 pm: tests in the next EC2 round (batch 283); keep the worktree, its merge is only staged.

### After the review (2026-12-26 20:23, code only, needs EC2)

Nothing of it was compiled or run. It is staged on top of the merge of bb79e92c7; patch against bb79e92c7: C:/Users/lhttjdr/.cobaltite/patches/T0703.patch.

1. Library of COPY: compared by the platform for GnuCOBOL, Micro Focus and IBM (literal, and path of the variable), for each case of its own where the platform is not known, on file systems with and without case; the folders in the name of a copybook too. Test `libraries_of_copybooks_by_platform_hrlhlhcomp02_hrcdrhcdir3g` (3 dialects × unix, windows, none), and the variable of IBM in `ibm_library_from_the_environment`.
   - Micro Focus without a platform: `COPY x OF sub` with the folder SUB is an error on Windows, where the copybook was found before. That is right: FOLD-COPY-NAME is there to find a member "when the library name on disk and the text-name in the COPY statement do not use the same upper-case and lower-case letters" (HRLHLHCOMP02 of Visual COBOL 7.0 and 12.0), for names of libraries too (HRCDRHCDIR3G of 11.0), and without the platform both have to give the same file. `platform = 'windows'` finds it. It is in sources.md (en, zh, ja).
   - Programs which are now refused and were not: without a platform, the same for GnuCOBOL and IBM on Windows; on Linux GnuCOBOL with a library folder in other letters, where the copybook was taken from elsewhere with a warning. With platform windows Linux now finds such a folder.
2. Java, platform windows on UNIX: `names_by_the_machine_with_the_platform_windows_bkfhfhnameu002` (UTF-8 as the interpreter; Shift_JIS and EUC-JP refused for a name and for a value the program sets; a value of the environment with bytes of no character).
3. The parameter `windows` of Cobol.fileName and onWindows, which nothing used, is removed, with its comment; the comment of mq_queue_manager.rs is corrected; the COBDATA case runs on Windows with a folder of unix_names.
4. Doubts. "./sub": right, a leading `.` is not counted now. A short name (`RUNNER~1`), which no folder lists, is no longer taken for other letters. extfh.cfg: now made with `/` as cobconfig; only the text of messages changes.

To run on EC2, besides the list in the log: `-p cobaltite-cobol`, `-p cobaltite-parser --test issues --test dialects`, `-p cobaltite-backend`, `-p cobaltite-cli --test copybooks`, `-p cobaltite-rules --test manual_pages`, golden (default sample).

Windows programs of the next round: parser.issues, cli.copybooks, cli.two_runs (with cobaltite), java.names_in_source_encoding, java.files_and_calls, runtime.lib, interp.mf_pipes (came with batch282, never run there).

Open, not part of this task:

- By reading: with Micro Focus `COPY "SUB/BOOK.cpy"`, a name with a folder and an extension, is not found (by_name_in compares the whole text with the names of files), while HHBUCHCOMP0D has such names. To be confirmed by a run.
- HRLHLHCOMP02 says that text-names, and libraries not in quotation marks, are always converted to upper case (7.0, 11.0; 12.0: text-names "if NOFOLDCOPYNAME is set"); Cobaltite looks for them as written, by NOFOLD-COPY-NAME (HRCDRHCDIR3G). On UNIX that decides which file is found.

### Review

2026-12-26 20:17 reviewer: **RETURN** on 2c1ec2e37 and da3b08a5e (by reading, nothing run). Two findings to fix, both small.

Confirmed:

1. crates/cobaltite-cobol/src/copybooks.rs:565 (InEachFolder) and :166 (libraries_in_case): with NameCase::EitherOf (GnuCOBOL without platform) the stops are filtered once, before in_each_folder tries both cases, and EitherOf filters nothing. Case: Windows, GC, no platform, folder SUB with BOOK.cpy, `COPY BOOK OF sub`: taken silently. docs/dialects/compatibility/sources.md says that without a platform both have to give the same file, else an error; Micro Focus does so (EitherOf of Extensions, :564). The filter has to run for each case. Same gap for IBM: locate_in_library (:505) passes no library, so with platform unix on Windows `COPY A OF "LIB"` takes the folder lib, against p. 440 of the Enterprise COBOL 6.4 guide, which the same doc paragraph cites. Tests: only Micro Focus with platform unix is covered (micro_focus_fold_copy_name). Missing: GC with unix and with no platform, MF with no platform (on Windows now an error where the copybook was found before: say so in Result), IBM with a literal.
2. crates/cobaltite-java/src/Cobol.java:702 and CobolFile.java:2200, 2254: behaviour on Linux changes for platform windows, and no test covers it. Case: Linux, JVM in UTF-8, platform windows, Shift_JIS source, ASSIGN "データ.txt": Java made the file under its UTF-8 name while the interpreter used the bytes of the program; now Java refuses. The new behaviour is right (os_name of cobaltite-runtime goes by the machine), but names_in_source_encoding.rs:28 always sets Unix. Add the case with Platform::Windows on Linux (refused in Shift_JIS, made in UTF-8 as the interpreter does).

Minor, in the same commit:

3. Cobol.java:664: the comment of fileName still says that `windows` tells the platform, "null if the machine does"; the parameter is not used, and the comment contradicts the new rule.
4. apps/cobaltite-cli/tests/mq_queue_manager.rs:10: "run everywhere with bash" no longer holds, they are ignored on Windows.
5. names_in_source_encoding.rs:261: the COBDATA case is skipped on Windows because of the drive colon; a folder of unix_names, as cobdata_subpaths uses, would keep it.

Doubts (not required):

- copybooks.rs:249: Path::components counts a leading `.` but drops it inside a path, so for the library "./sub" the last part of the copybook path is compared too. On Windows with platform unix and -I given by a short name the copybook would be missing.
- crates/cobaltite-runtime/src/handler.rs:209 still joins $COBDIR/etc/extfh.cfg with the separator of the machine, as cobconfig did; only the text of messages differs.

Checked, no finding:

- MQ: the reason is true. The log of run 51878155145 has "Windows Subsystem for Linux has no installed distributions" as the output of bash. The four tests check shell scripts, not the product, and still run on Linux.
- Other test changes adapt paths, line ends or encodings; the skipped dd_/DD_ pairs are one variable on Windows. No product defect found hidden by them.
- from_here: the same on Linux by reading (getcwd is already canonical), tested with a symbolic link; run, Java and native share the one function.
- cobconfig: Linux opens the same file (an empty COBDIR is filtered out before); tested by the where_the_file_* tests; 14.2 of cyconf and BB243390046.15153/19. The COPY rule for Micro Focus rests on HRCDRHCDIR27 and HRCDRHCDIR3G.
- platform against machine: the remaining uses of onWindows in CobolFile are rules of the filename mapping, devices and COBDATA.
- test.yml: only the toolchain changes (1.91.1 to 1.100.1, both jobs); triggers, jobs and minutes as before, no secrets. rust-version 1.91 is no longer tested; the author has that in hand.
- Docs: en, zh and ja changed together, conclusions only, no task ids.
- 2026-12-26 20:17 pm: review RETURN (library case for other dialects, a missing Java test); fixes sent to the author, code only.
- 2026-12-26 20:24 pm: re-review of the patch; T0760 and T0761 made from its open points.

### Review, second round

2026-12-26 20:26 reviewer: **RETURN** on patches/T0703.patch against bb79e92c7 (by reading, nothing compiled or run). Findings 1 to 5 of the first round are fixed in the code; two small corrections are left, of a message and of the evidence. No third review needed if only these change.

To fix:

1. crates/cobaltite-cobol/src/copybooks.rs, in_each_folder, NameCase::EitherOf: the refusal for GnuCOBOL without a platform is right (Windows takes SUB/BOOK.cpy, UNIX another file), but its message can be false. Case: Linux, GC, main/BOOK.cpy and main/SUB/BOOK.cpy, `COPY BOOK OF sub`: the message says that the compiler takes "none on UNIX", while cobc on UNIX, and Cobaltite with platform unix, take main/BOOK.cpy with the warning "not found in library sub, which is ignored". It should say that none is in the library sub on UNIX, or name the file taken there. libraries_of_copybooks_by_platform_... has no copybook outside the library, so this case is untested: add it for GC with unix (warning) and with no platform (error).
2. The quotation of HRLHLHCOMP02 is cut so that its meaning changes. The page (Visual COBOL 7.0) ends "... do not use the same upper-case and lower-case letters **for the library member name**": it is about the member, not the folder of the library. It is given as evidence for library names in sources.md (en, zh, ja), in the comment of the test and in "After the review". Evidence for libraries is HRCDRHCDIR3G ("テキスト、および登録集名に対して有効", 11.0). Quote the whole sentence for the member, or drop it.
   - The same page says that library names without quotation marks "are always converted to upper case". By that, `COPY x OF sub` finds the folder SUB on both platforms, which is just what this patch now refuses for Micro Focus without a platform and worked on Windows. T0761 decides it. Until then the sentence of sources.md should not rest on HRLHLHCOMP02.

Not required:

- copybooks.rs, folder_in_case: each part the program or the variable names is compared by listing the folder above it, and each listing goes into the inputs of the unit. For an absolute path (IBM, `MYLIB=/home/u/copy`) these are /, /home and /home/u, so any new name in the home folder changes the key in index_cache.rs and the unit is analysed again. The result stays right; only the incremental reuse is lost.
- handler.rs:209: with platform windows the message now has `C:\cob/etc/extfh.cfg`, where the page has `%COBDIR%\etc\extfh.cfg`; Java still gives the separator of the machine.

Checked, no finding:

- Library case: filtered for each case for GC, MF and IBM (literal and variable), also the folders in a copybook name; "./sub" and short names are handled. Pro*COBOL (Extensions::First) and the other dialects are as before.
- Java: all callers of fileName, onWindows and toSystem have the new signatures. The new test for platform windows on UNIX drives the name, the value set by the program and the value of the environment to their refusals, and compares UTF-8 with the interpreter.
- test.yml: the 1.91.1 check is in the Linux job terminal, on pushes to main, pull requests and by hand; no secrets, no Windows minutes. It has 30 minutes together with the terminal test, and its time is not measured. It checks without --tests, so test code is not covered. If it fails, the job note does not mark the tree as tested.
- two_runs.rs: MF:3.2 has platform unix on each machine, as the product demands (only the UNIX book is here), with a rules file for each platform. The other versions are unchanged.
- The patch is the same as the worktree without .claude.
- 2026-12-26 20:30 pm: second review: a message and a quotation; T0761 is settled first, as it decides whether COPY x OF sub may be refused.

### After the second review (2026-12-26 20:35, code only, needs EC2)

Not compiled or run. patches/T0703.patch is overwritten (against bb79e92c7, tree a2fc63e5); the increment over what was reviewed is `git diff a5f1a10e a2fc63e5`.

1. Message of in_each_folder: for a library it says "none in the library on UNIX". Test gnucobol_library_in_other_letters_with_a_copybook_outside_it: windows, unix (the copybook outside, with the warning), no platform (error).
2. The cut quotation of HRLHLHCOMP02 is gone from sources.md (en, zh, ja) and the test comment; HRCDRHCDIR3G is the evidence for libraries.
3. T0761 is settled and contained: `COPY x OF sub` of Micro Focus finds SUB on every platform and without one. Only a literal in other letters (`OF "sub"`) is refused without a platform. This replaces what point 1 of "After the review" says of Micro Focus.

### Review, third round

2026-12-26 20:53 reviewer: **PASS** on the increment a5f1a10e to a2fc63e5 (by reading, nothing compiled or run). Both points of the second round are fixed; the message and the test for a copybook outside the library are right. T0761, which is in the same patch: PASS, see its file, with a correction of docs/evidence/micro-focus.md and sources.md before the commit.
- 2026-12-26 20:57 pm: third review PASS; waits for the EC2 round.
- 2026-12-27 00:33 reviewer: patches/T0703.patch at tree a4ddd8f6 differs from the reviewed a2fc63e5 only in the docs of T0761 and one test comment: **PASS** stays.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### EC2 round, 2026-12-27 00:45 to 01:25

Committed: 5d46b222a (merge of bb79e92c7, tree a4ddd8f6 as reviewed, with T0761), then 5c9107a1c (T0760). No change of behaviour after the review.

- Checks: workspace with tests 0 warnings; `cargo +1.91.1 check --workspace` passes, with one warning only that version gives, which is not from this task (unused `u`, crates/cobaltite-semantics/src/storage.rs:358).
- Linux, both commits together: 3454 passed, 3 failed (cobol, core, runtime, parser, plsql, java, interp, backend, grammars, rules, native, 15 test files of cli with the golden sample). Two were wrong tests of T0760 (see there), one manual_pages, which had read a link that win.sh puts into the sources for the Windows build going on at the same time. All three pass in the rerun of copybooks (11) and manual_pages (3) on the final tree. The rest was not run again, as only copybooks.rs changed.
- 5d46b222a by itself: check 0 warnings, 599 passed (rules, grammars, cobol, backend, parser issues and dialects, cli copybooks).
- Skipped on Linux: ODBC (COBALTITE_ODBC not set) and the class library of Personal COBOL 1.1.
- Windows, built on EC2, run here with a short-named TEMP: runtime.lib 162, parser.issues 75, cli.copybooks 11, cli.two_runs 13, java.names_in_source_encoding 18, java.files_and_calls 23, 0 failed. The compiled programs in cli.two_runs and cli.copybooks are skipped there (no clang). interp.mf_pipes has no test on Windows (`#![cfg(unix)]`).

For win.sh: do not run it while tests of the same worktree run on the box (the link `crates/cobaltite-interp/tests/sql/C:`), nor start two uploads of one worktree at once (they share the folder `new`).
- 2026-12-27 01:24 pm: committed, Linux and Windows green, no change after the review.
