---
id: T1138
title: Windows: two tests of batch 296 red
short: Windows 两个测试失败
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1138
branch: t1138-windows-tests
depends: []
claims: []
progress: 35
actual_min: 5
started: 2026-12-29 23:10
updated: 2026-12-29 23:15
commits: [37d2a1d7e]
batch: 297
---

## Brief

GitHub run 52517368785, Windows, 2 failures. (1) apps/cobaltite-cli/tests/call_cases.rs, case calls-257 rc-status-large: RETURN-CODE 263 ends with 263 in run, compiled and Java; the case expects the 8 bits of Linux. A process of Windows has a 32-bit exit code: say in design and docs what holds on each system, and let the case expect it. (2) flow_trace.rs, the_graph_has_what_the_runs_show: 'names-iso-2022-jp-separator-mf: there is nothing to compare: Empty'. Find out why the run gives nothing on Windows (file name, encoding or line end), and whether a user would meet it: then it is a defect of the program, not of the test. Also look at the tests of apps/cobaltite-cli after source_cases (strings_cases ... written_files, three_ways): Windows did not reach them within 120 minutes; name what in them depends on Linux. Loops of README, Stages.

## Cases

| Row | Input | Expected | Source | Test (loop 2) |
| --- | --- | --- | --- | --- |
| CALLS-257 (changed) | MF: STOP RUN with RETURN-CODE 263 | 7 on Linux and macOS, 263 on Windows; run, compiled, Java | HRLHLHPDFC06 (VC 11.0 ja); POSIX exit(); Microsoft ExitProcess (UINT), GetExitCodeProcess (DWORD) | call_cases, with `--- status 7 windows 263` |
| FLT-022 (new) | names-iso-2022-jp-separator-mf in flow_trace | UNIX: refused, nothing recorded; Windows: a record, which is Empty; Missing or comparable fails | ours, as the rows beside it | the_graph_has_what_the_runs_show |
| FILES-1025 (new, `no-test` until loop 2) | MF on Windows: OPEN OUTPUT of 渥.dat in ISO-2022-JP | BEFORE, OPENED, status 0, the file 渥.dat; Java refuses the encoding, not yet | BKFHFHNAMEU002 (ED 11.0 ja); Microsoft, Naming Files | new, `#[cfg(windows)]`, in run_time_names_in_source_encoding.rs; and `windows:OPENED` in the .shows for compiled |

check, lint and graph: none of the three looks at the exit status or at the bytes of a file name; nothing changes there. Other ends of a run (GIVING, called program, -1, 256, 300, GC) have their rows with a Windows number: CALLS-006, 307 to 310, 326, 330.

Loop 2, tests only, no product code:
1. call_cases.txt: status line and title of calls-257. `table_and_cases`: `(Windows: n)` of a row and `windows n` of its case are the same, so Linux sees one of them missing.
2. flow_trace.rs: on Windows REFUSED_ON_UNIX counts as NOTHING_TO_COMPARE.
3. compile.rs: prefix `windows:` in .shows, beside `unix:`; the line `windows:OPENED`.
4. the new Windows test of FILES-1025; then the row gets its test, `yes` for run and compiled, and `ok`.

## Log

- 2026-12-29 23:15 runtime-engineer: loop 1 done by reading, nothing compiled or run. Progress 35 % = design of three loops.

## Time

- 2026-12-29 23:10 → 2026-12-29 23:15 runtime-engineer (5 min, loop 1)

## Result

Both are faults of the tests; no defect of the program found, no user is affected.
- calls-257: the program does what docs/using/status.md says (whole number on Windows). The case was the only one of its kind without `windows <n>`.
- flow_trace: the program runs on Windows, but no statement uses a data item, so the record is Empty. In run 52384149347 (batch 292) it was "a record": c1bf33102 made a record without comparable accesses Empty at about the time 33458de46 took the program out of REFUSED for Windows. compile.rs, which runs the same program both ways, passed on Windows in run 52517368785, but its .shows asserts only BEFORE there: hence FILES-1025.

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
