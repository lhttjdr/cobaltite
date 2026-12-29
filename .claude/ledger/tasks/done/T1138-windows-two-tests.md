---
id: T1138
title: Windows: two tests of batch 296 red
short: Windows 两个测试失败
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1138
branch: t1138-windows-tests
depends: []
claims: []
progress: 100
actual_min: 8
started: 2026-12-29 23:10
updated: 2026-12-30 05:17
commits: [37d2a1d7e, 5288068c7]
batch: 297
---

## Brief

GitHub run 52517368785, Windows, 2 failures. (1) apps/cobaltite-cli/tests/call_cases.rs, case calls-257 rc-status-large: RETURN-CODE 263 ends with 263 in run, compiled and Java; the case expects the 8 bits of Linux. A process of Windows has a 32-bit exit code: say in design and docs what holds on each system, and let the case expect it. (2) flow_trace.rs, the_graph_has_what_the_runs_show: 'names-iso-2022-jp-separator-mf: there is nothing to compare: Empty'. Find out why the run gives nothing on Windows (file name, encoding or line end), and whether a user would meet it: then it is a defect of the program, not of the test. Also look at the tests of apps/cobaltite-cli after source_cases (strings_cases ... written_files, three_ways): Windows did not reach them within 120 minutes; name what in them depends on Linux. Loops of README, Stages.

## Cases

| Row | Input | Expected | Source | Test (loop 2) |
| --- | --- | --- | --- | --- |
| CALLS-257 (changed) | MF: STOP RUN with RETURN-CODE 263 | 7 on Linux and macOS, 263 on Windows; run, compiled, Java | HRLHLHPDFC06 (VC 11.0 ja); POSIX exit(); Microsoft ExitProcess (UINT), GetExitCodeProcess (DWORD) | call_cases, with `--- status 7 windows 263` |
| FLT-022 (new) | names-iso-2022-jp-separator-mf in flow_trace | UNIX: refused, nothing recorded; Windows: a record, which is Empty; Missing or comparable fails | ours, as the rows beside it | the_graph_has_what_the_runs_show; it proves only that there is a record |
| FILES-1025 (new, `no-test` until loop 2) | MF on Windows: OPEN OUTPUT of 渥.dat in ISO-2022-JP | BEFORE, OPENED, status 0, the file 渥.dat; Java refuses it when it translates, with the words in the row, by the rules for UNIX and Windows | BKFHFHNAMEU002 (ED 11.0 ja); Microsoft, Naming Files | new, `#[cfg(windows)]`, in run_time_names_in_source_encoding.rs; and `windows:OPENED` in the .shows for compiled; `assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002` of cobaltite-java with `on(Platform::Windows)` too |

check, lint and graph: none of the three looks at the exit status or at the bytes of a file name; nothing changes there. Other ends of a run (GIVING, called program, -1, 256, 300, GC) have their rows with a Windows number: CALLS-006, 307 to 310, 326, 330.

Loop 2, tests only, no product code:
1. call_cases.txt: status line and title of calls-257. `table_and_cases`: `(Windows: n)` of a row and `windows n` of its case are the same, so Linux sees one of them missing.
2. flow_trace.rs: on Windows REFUSED_ON_UNIX counts as NOTHING_TO_COMPARE.
3. compile.rs: prefix `windows:` in .shows, beside `unix:`; the line `windows:OPENED`.
4. the new Windows test of FILES-1025; then the row gets its test, `yes` for run and compiled, and `ok`.

## Log

- 2026-12-29 23:15 runtime-engineer: loop 1 done by reading, nothing compiled or run. Progress 35 % = design of three loops.
- 2026-12-29 23:18 runtime-engineer: the three points of review 1 corrected in 5288068c7. The tests of loop 2 are written, not compiled and not committed: ~/.cobaltite/patches/batch297/t1138/t1138-loop2-tests.patch, on 5288068c7. Progress 50 %.
- 2026-12-29 23:21 runtime-engineer: patch of loop 2 written again, t1138-loop2-tests-2.patch beside the first, on 5288068c7; not compiled, not committed; rustfmt reads the five Rust files. Progress 60 %.

## Time

- 2026-12-29 23:10 → 2026-12-29 23:15 runtime-engineer (5 min, loop 1)
- 2026-12-29 23:17 → 2026-12-29 23:18 runtime-engineer (1 min, after review 1)
- 2026-12-29 23:20 → 2026-12-29 23:21 runtime-engineer (1 min, loop 2, after review 2)
- 2026-12-29 23:22 → 2026-12-29 23:23 runtime-engineer (1 min, loop 2, after review 3)

## Result

Both are faults of the tests; no defect of the program found, no user is affected.
- calls-257: the program does what docs/using/status.md says (whole number on Windows). The case was the only one of its kind without `windows <n>`.
- flow_trace: no statement of the program uses a data item, so the record is Empty. That it opens the file on Windows is known from the code only (UFI015 is asked under `cfg!(unix)`), until FILES-1025 has run there. In run 52384149347 (batch 292) it was "a record": c1bf33102 made a record without comparable accesses Empty at about the time 33458de46 took the program out of REFUSED for Windows. compile.rs, which runs the same program both ways, passed on Windows in run 52517368785, but its .shows asserts only BEFORE there: hence FILES-1025.

### What depends on Linux, strings_cases to written_files and three_ways

The brief says that Windows never reached them; the logs say otherwise. Run 52468572663 (71a5ff7b3, batch 295) ran those which existed then: all passed but 2 of two_runs, corrected in batch 296 (T1129) and not yet seen on Windows. source_cases, strings_dialects and string_subscripts are new since.

| Test | Limited to Linux or UNIX | On Windows |
| --- | --- | --- |
| source_cases | nothing | new; no name with other case, no path in a message found |
| strings_cases, strings_dialects, string_subscripts | nothing | CR LF is taken out; the guide and the two included programs are LF by .gitattributes |
| table_cases | nothing; `platform = 'unix'` in its rules for MF and RM | 403 report cases among the new ones; no status above 127 |
| terminal | nothing | passed twice |
| three_ways | the whole file, `cfg(target_os = "linux")`: fork, sched_setaffinity, signals, `sh`, `nproc` | 0 tests, by design |
| two_runs | 12 of its tests for Linux (/dev/full, a library loaded into the process, folders of another user), 11 for UNIX (symbolic and hard links, permissions); 1 for Windows alone | to watch: the 2 of T1129 (changes_whose_file_was_removed_and_made_anew…, lost_changes_are_not_written_over…), and the new a_suppressed_key…, a_corrupt_index…, statuses_of_rm_cobol_between_runs… |
| two_runs_sequences | 2 for UNIX | the third passed |
| unit_test | 1 for Linux (/dev/full) | passed |
| unspecified | 2 for UNIX (pipes, `sh`) | passed; one test has a new part |
| user_rules, with_data | nothing | changed since; every way writes LF, also Java |
| written_files | 2 for UNIX (`sh` and TMPDIR; links and permissions), a link inside a third | passed |

By reading I expect none of them red but cannot rule it out.

## Notes for others

- gh run list at about 23:13 showed no run under way: 52517368785 is the newest and completed, and main was 6 commits ahead of origin. The run in four parts seems to need the push.
- Hard links are one file on Windows too (T0793), but the tests of two_runs for them are for UNIX only; whether mf_one_path.rs has them on Windows was not looked at.

## Review 1 (RETURN)

T1138 design review (37d2a1d7e), by reading, nothing run: **RETURN**. Both causes are test faults and the approach is right. Three points in the design text need correcting.
1. design/cases/files.tsv FILES-1025, source: "only the character / is reserved (Microsoft, Naming Files)" is wrong as written. As I know the page (not reopened), it reserves < > : " / \ | ? *. Write that these are characters, not bytes, and that 渥 is none of them.
2. FILES-1025, Java: the refusal on Windows has no test, and none is planned. `assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002` runs only with `on_unix()`. Plan it with `on(Platform::Windows)` too (the helper is in that file), and put the words of the refusal in the row.
3. design/flow-trace.md:46 "On Windows it runs to its end", and FLT-022 "Windows runs": the log does not prove this. `Empty` only means `uses == 0` (flow/mod.rs:528), which a refusal at OPEN would give too, and .shows asserts only BEFORE on Windows. The code supports it (runtime files.rs, UFI015 only under `cfg!(unix)`). Say that FLT-022 proves only that a record exists, and that FILES-1025 proves the file is written.
Cause 1, proved: the log has 263 for run, compiled and Java; call_cases.txt:5392 has no `windows`, while seven other cases do. 7 and 263 follow from HRLHLHPDFC06 (read in ED 11.0 ja: the operating environment decides the size) and the POSIX and Windows rules; docs/using/status.md:177 already says so.
Cause 2, proved: the log says `Empty`, not `Missing`, and no statement of the program uses a data item.
Do the changes still catch defects? Yes. 263 is compared exactly in all three ways; `table_and_cases` would catch a missing Windows number (it does not compare status yet, loop 2). A missing or comparable record still fails. `windows:OPENED`, the comparison of run's and the compiled program's files, and the new disk test catch a wrong refusal or a wrong name.
For loop 2: CALLS-257 and FLT-022 already say `ok` while their tests are red on Windows, so this commit must not be merged without the test changes. The new tests need a Windows run; Linux cannot prove them.
Not checked: the author's table of Linux-only tests, and the account of c1bf33102 and 33458de46 beyond their dates.

### Answers to review 1, 2026-12-29 23:18

1. The page was opened: the source of FILES-1025 and design/files.md have its list of reserved characters, and say that they are characters.
2. The words of Java's refusal are in the row; its test is in the patch for both platforms and runs on Linux.
3. flow-trace.md and FLT-022 claim only the record, and point to FILES-1025 for the file.
37d2a1d7e and 5288068c7 are not to be merged without the patch: CALLS-257 and FLT-022 say `ok`, and their tests are red on Windows without it.

## Review 2 (RETURN)

T1138, by reading, nothing compiled or run. The patch applies to 5288068c7.
**(1) Design: PASS.** All three points are corrected. The reserved characters are listed as characters, not bytes. Java's refusal has its words and both platforms. FLT-022 claims only that a record exists and points to FILES-1025.
**(2) Tests: RETURN**, for one point (FILES-1025); the rest is right.
- run_time_names_in_source_encoding.rs, `..._on_windows_bkfhfhnameu002`: the row says "MF on Windows", but the test's `shown` goes through `lowered_with`, which sets `rules.platform = Platform::Unix`. So on a Windows machine it maps the name by the rules for UNIX (`mapping_of_micro_focus`, ir/files.rs:715, gives `windows: Some(false)`). Nothing checks the name on disk with `platform = windows`, or with none, the default of the command line.
- compile.rs does not close this. It runs without a platform, but asserts only `exit Some(0)` and `OPENED`, and that run and compiled wrote the same files. `names_on_disk` returns early outside UNIX, so a wrong name written by both would pass.
- Correction: run the Windows test with `Some(Windows)`, `None` and `Some(Unix)`, with the same assertions each time. For the compiled program, also let a Windows name be checked in compile.rs. By reading I expect the program to pass; this is a gap in the test, not a defect found.
Right as they are:
- calls-257: status 263 is compared on Windows, and `table_and_cases` now compares both numbers on every system. The seven older rows and cases agree.
- FLT-022: `has_nothing` applies only under `cfg!(windows)`; Missing or comparable still fails. The `windows:` prefix is skipped on UNIX and the `unix:` lines still hold there.
- Java: both platforms, longer message, `data.txt` still translated. Nothing is weaker on Linux, and there is no product code in the patch.
For loop 3: the `#[cfg(windows)]` test is not even compiled on Linux, so FILES-1025 can be `ok` only after a Windows run.

### Answers to review 2, 2026-12-29 23:21

- The Windows test runs by the rules for Windows, without a platform and by those for UNIX, with the same assertions.
- compile.rs: a line of `<name>.disk` with `windows:` is the name in characters, checked on Windows; names-iso-2022-jp-separator-mf.disk has 渥.dat. It is checked in the folder of run, and the files of the compiled program have to be the same.

## Review 3 (RETURN)

T1138 test patch 2, by reading; it applies to 5288068c7, nothing compiled or run. **RETURN**, for one false comment. The code of the tests is right, and my earlier point is met.
- **To correct:** run_time_names_in_source_encoding.rs, "by the rules for Windows its element `tmp` is mapped by the variable TMP" (also in the task file). `mapped_by` (runtime files.rs:4832-4834) looks for `dd_tmp`, then `DD_tmp`. It looks for the bare name only with ASSIGN EXTERNAL or `$`, as BKFHFHNAMEU002 says. A literal is not external (`assigned_name`, ir/files.rs:1055), so TMP does not count here. Remove the comment and use a folder in CARGO_TARGET_TMPDIR, or give a true reason for the one beside it. If a run did show TMP mapping it, that is a product defect: report it.
- **Three platforms:** `lowered_on` sets the platform for real, and the UNIX tests still get `Some(Unix)`. With `None`, the `\` and `/` mappings give the same path when no `dd_` variable matches, so it is not refused.
- **Types of the `cfg(windows)` part:** I found no error. `&[&source]` coerces to `&[&str]`, `Vec<OsString>` compares with `[&str; 1]`, `Vec<u8>` with `b"abc"`, and `&Vec<Program>` coerces to the slice.
- **`.disk`:** `windows:` lines are compared as UTF-8 on Windows and skipped on UNIX; the hexadecimal lines are still checked on UNIX. Run's name is checked, and the compiled program's through the equal file lists. Nothing is weaker on Linux, and there is no product code.
- **State of FILES-1025:** `ok` is acceptable. design/README.md:38 has the mark ` (windows)` for this, `design_cases` requires it, and FBR-049 does the same. `no-test` would be wrong, as such a row has no `yes` and no test. But `ok` in the table is no proof of a run: loop 3 passes only after a Windows run shows both this test and compile.rs green. Until then the report says "not run on Windows".
After that correction I only need to see the changed lines.

### Answer to review 3, 2026-12-29 23:23

The comment was wrong, from reading and not from a run: `mapped_by` looks for `dd_tmp` and `DD_tmp`, and for the bare name only with ASSIGN EXTERNAL or `$`. It is gone, here too, and the folder is in CARGO_TARGET_TMPDIR. Patch: t1138-loop2-tests-3.patch; nothing else changed since -2.

## Review 4 (PASS)

T1138 test patch 3, by reading: **PASS**. The false comment is gone, the folder is `names-platforms-<pid>` in CARGO_TARGET_TMPDIR, and nothing else changed; it applies to 5288068c7.
The types are right (`Path::join` gives the same `PathBuf`), and by the code `tmp` is mapped only by `dd_tmp` or `DD_tmp`, so the folder is safe there.
Open for loop 3: nothing is compiled or run yet. FILES-1025, FLT-022 and CALLS-257 need a green Windows run; the task file still has the wrong sentence about TMP, to be removed.
- 2026-12-30 03:13 pm: in main (6a6b5bda6); closes when the Windows run 52583231010 is green for FILES-1025, FLT-022, CALLS-257 and integration case 33.
- 2026-12-30 05:17 pm: proved on Windows (run 52583231010 at 6a6b5bda6, cancelled at 120 minutes after them); its tests in interp and Java for Windows have not run yet.
