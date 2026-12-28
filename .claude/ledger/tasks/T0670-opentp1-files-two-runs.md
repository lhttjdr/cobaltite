---
id: T0670
title: OpenTP1 - two separate runs on the same DAM or TAM files
short: OpenTP1 两个程序同时运行
state: ready-to-merge
worktree: ../koopa-rs-t0670-opentp1-two-runs
branch: t0670-opentp1-two-runs
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
progress: 100
actual_min: 31
finished: 2026-12-29 01:59
commits: [385ff539e, 6fe3e906b, 8b4722a43, e44882aa6]
started: 2026-12-29 00:29
updated: 2026-12-29 01:59
claims: [cobaltite-description opentp1/data.rs, opentp1.rs of cobaltite-cli/tests, opentp1 parts of docs/using/input and compatibility]
depends: [T0609]
---

## Brief

From the second review of tasks/T0609-*.md:

1. Two cobaltite runs on the same DAM or TAM files are not kept apart: a TAM table is held in memory, so one commit can overwrite the other silently. Lock the files between runs, or refuse the second run with a message. Look at what T0628 does between processes.
2. If taking back a renamed table fails, the temporary copy of the old table is deleted too: keep it and name it in the message.

Tests with two processes; docs in three languages (T0609 adds a sentence on the limit: replace it).

### Reviewer's look at the table, 2026-12-29 00:37 (rows to add or change)

1. Row 17: the old table cannot be written beside (disk full) while a rename is taken back: the old content is lost now. Keep the old file aside before the rename.
2. Row 17: a commit in place (DAM; TAM with MFY or STR) has no copy to take back: keep the old bytes in a named file, or say in message and guide that there is none.
3. Row 10: split: killed before the commit (file as before) and during it (parts new, `.new` can stay; guide README.md:491); the lock hinders nobody after either.
4. Row 14: a run of another dialect takes no lock (compatibility/execution.md:1454). PM: tell it in the guide, no change here (T0702). Add MF OPEN INPUT beside FCHR and beside MFY (9/065).
5. The second run starts while the first writes its commit: no "nothing was executed" from half a record; read again at first use; a damaged table is still refused at the start.
6. Refused in the middle of a transaction (X changed, then Y is taken): X as before (PROG0060); blocks of a DAM file with recoverable = false stay. Two runs taking X and Y in opposite orders: no hang.
7. A normal end with an open transaction commits (PROG0060): the lock lasts until that is written.
8. DAM OPEN 'B', STAT, CLOS, STRT, END read no data and go on beside a writer. One host file under two descriptions, another logical name, a symbolic link, or as DAM and as TAM: the same lock.

## Time

- 2026-12-29 00:29 → 2026-12-29 01:24 runtime-engineer (22 min)
- 2026-12-29 01:34 → 2026-12-29 01:48 runtime-engineer (return, together with T0675: 9 of 14 min)

## Cases

What is locked: the file of the host, by the lock of T0844 (`<name>.cobaltite-lock`, run_lock.rs), from the first use of the file in the run to its end; the TAM table is read again when the lock is had. No page has this case (one OpenTP1 system has its files for itself), so it is a refusal of ours, not a status 01602/01736. "refused" = at the call, nothing of the call done.

| # | First run (still running) | Second run | Expected |
| --- | --- | --- | --- |
| 1 | DAM READ for reference; TAM FCHR | the same | both 00000, no message |
| 2 | DAM READ for reference | READ for update, WRIT, OPEN of the whole file | refused |
| 3 | TAM FCHR | FCHU, MFY, STR, ERS | refused |
| 4 | DAM READ for update, WRIT (also recoverable = false), OPEN whole | READ for reference, READ for update | refused |
| 5 | TAM update, not committed | FCHR, MFY | refused |
| 6 | TAM or DAM update, committed, still running | any use | refused until the first run ends |
| 7 | the same, rolled back | any use | refused until the first run ends |
| 8 | first run ended normally, by commit | update | sees the change, both changes in the file |
| 9 | first run failed (abnormal end) | update | file as before the first, second goes on |
| 10 | first run killed | update | the same; the empty lock file left hinders nobody |
| 11 | started before the first run opened anything, uses the table only after that one committed and ended | update by the second | its table is read again: both changes stay |
| 12 | uses one file | uses another file of the same description | both go on |
| 13 | both read one file, then one updates | - | refused, nothing lost; once the other has ended it goes on |
| 14 | TAM or DAM in use | a COBOL file (MF) on the same path, OPEN I-O | 9/065, by the same lock |
| 15 | single run: all tests of today | - | as they are, no file left beside the data |
| 16 | folder where no lock can be made, single run | - | reads as today; an update goes on with a warning, as T0844 does |
| 17 | undo of a commit: the old table cannot be put back | - | the copy `<name>.<process>.old` stays and the message names it |

Rows added after the reviewer's look (his point in brackets):

| # | Case | Expected |
| --- | --- | --- |
| 18 | [1] the old table is taken back on a full disk | it has a second name (hard link, else a copy made before any file is changed), so taking back writes nothing |
| 19 | [2] blocks or records changed in place cannot be put back | the message and the guide say there is no copy |
| 20 | [3] killed during the commit | what stays, an empty lock and `.new`, hinders nobody (the test makes that state itself; the moment cannot be hit) |
| 21 | [4] MF OPEN INPUT beside FCHR / beside MFY | 00 / 9/065; other dialects take no lock: guide |
| 22 | [5] second run starts while a part of a record is in the table | not refused at the start, read at its first use; damaged without another run: refused at the start |
| 23 | [6] refused after a change of another file; X and Y in opposite orders | X as before, blocks of recoverable = false stay; one is refused, the other goes on |
| 24 | [7] normal end with an open transaction, second run at that moment | refused, or finds the new record; never the old one |
| 25 | [8] OPEN 'B', STAT, CLOS, STRT, END beside a writer; one file by another logical name, a link, as DAM and TAM | go on; the same lock |

compile and Java refuse `[opentp1]` before the start: does not apply (tests exist). Programs of today which stop: two runs at once on one file of which one updates. Hard links: two names, two locks (as T0844); the guide says so.

## Log

- 2026-12-26 12:13 pm: created from the review of T0609.
- 2026-12-26 12:38 pm: T0676 brings a lock between separate runs; use the same one here.
- 2026-12-29 00:31 runtime-engineer: case table stands (from reading the code; progress 10 % = table of the steps table, code, tests, docs).
- 2026-12-29 00:51 runtime-engineer: all 8 points taken in; committed 385ff539e. Pool machine: opentp1 86/86, two_runs 80/80, runtime one_path 18/18 and run_lock 9/9, description opentp1 1/1, manual_pages 3/3, check --workspace --tests 0 warnings. Running: the new tests against the code without the lock.
- 2026-12-29 01:24 runtime-engineer: all committed; precheck of 8b4722a43 against 7d931e747: ok (commit, text, check, clippy, rules, tests); opentp1 90, description 85, runtime 210, interp lib 2, rules 31, 0 failed. On d948c2dce, not on the final 8b4722a43: two_runs 80; the interp binaries mf_record_locks, mf_one_path, micro_focus_conventions, described: 13, 27, 41, 27 passed (the output does not say which is which), 0 failed. Not run: whole workspace, golden full, NIST, Java, Windows.
- 2026-12-29 01:30 rules-reviewer: RETURN, first review of 385ff539e and 6fe3e906b (read only, nothing run): the call which takes a DAM file checks its blocks against the count from the start of the run (data.rs:1155 before :914), so WRIT can write past the end of a file which became shorter; the refusal of a damaged file at its first use has no test; first run with READ 'M', FCHU or OPEN 'F' only, and two limits of the guide, have no test.
- 2026-12-29 01:59 runtime-engineer: all 5 points of Review 1 corrected in e44882aa6 (Answers below). precheck of e44882aa6 against 7d931e747: ok (commit, text, check, clippy, rules, tests); opentp1 98, description 85, interp lib 2, runtime 210, rules 31, 0 failed. Also on e44882aa6: two_runs 80, mf_record_locks 41, mf_one_path 27, micro_focus_conventions 27, described 13, 0 failed. Not run: whole workspace, golden full, NIST, Java, Windows. Proof on 8b4722a43 with the new tests: 2 of 6 fail there (blocks_are_counted_again, the_number_of_a_record_locked), the 4 others cover what was already right.
- 2026-12-29 02:01 rules-reviewer: PASS, second review of e44882aa6 (read only, nothing run): all 5 points dealt with. May follow: design step 2 is wrong on the order (the lock now comes before 01600, 01604, 01605, 01641 of DAM); the second count check in has_blocks (data.rs:1181) can never fire, as has_file does not count again; `.new` has the default permissions until it is whole (data.rs:489, missed before).

## Result

- A run takes `<name>.cobaltite-lock` of T0844 at its first use of the data of a DAM file or TAM table, shared to read, alone to update, until its end. Refused at the call otherwise. The table is read again when the lock is had.
- A commit copies a table which it replaces to `.old` before any file is changed (a copy, no hard link); if it cannot be put back it stays and is named. A DAM file's blocks are counted again once the lock is had.
- Design: design/opentp1-files.md; cases: design/cases/opentp1-files-between-runs.tsv (34), each with a test.
- 9 of the 11 tests with two runs fail with the lock taken out; the other two (a failed or killed run, the commit at the end) hold without it.
- Stops programs of today: two runs at once on one file of which one updates. In the guide.
- Not tested: a kill during the commit itself (the test makes the state it leaves).

## Review 1 (RETURN, 8b4722a43)

1. data.rs:1155-1161 against :912-914, :1387-1394: `dam_blocks` checks the block number against the count from the start of the run; `has_file` reads the new count only afterwards. Shorter file (10 blocks; an MF run writes it anew with 4; first use WRIT of block 9): 00000 and a hole of zeros. Longer file: a valid block gets 01606, the lock is not taken. TAM is right. Check again after the reading; rows and tests for both.
2. data.rs:912-917, "nothing of the call was executed" at the first use, has no test (run 1 killed in the middle of an in-place commit, run 2 then FCHR; :2659 covers only the start).
3. Rows narrower than the table of the task: OFR004 only WRIT as the first run (READ 'M', FCHU, OPEN 'F' missing, the guide claims them); STR beside a reader missing from OFR003.
4. OFR016, OFR029 are reachable and claimed in the guide: tests.
5. Doubt: `.old` after a kill between `second_name` and the rename is a hard link to the live table; a later in-place commit changes both, so it is no longer the table before the commit. Correct it or the guide.
Not here: pending changes of an MF run (`<name>.cobaltite-records`) which OpenTP1 does not look at: T0876.

### Answers (e44882aa6)

1. Corrected: `dam_blocks` takes the lock first and then checks the count; READ for update and stores check again when the lock becomes one for updates; STAT counts afresh before the first use. TAM was right. Tests: blocks_are_counted_again_at_the_first_use (DAM, shorter and longer file); it fails on 8b4722a43.
2. Test: a_file_damaged_after_the_start_is_told_at_its_first_use.
3. Test: a_run_beside_one_which_locks_for_updates (READ 'M', FCHU, OPEN 'F' as the first run); STR added to the reading test.
4. Test: what_the_lock_between_runs_does_not_see (OFR016, OFR029).
5. Corrected in the code: `.old` is a copy, written as `.new` and renamed. Unit test extended.
