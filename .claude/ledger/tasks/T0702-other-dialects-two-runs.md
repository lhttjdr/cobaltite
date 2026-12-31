---
id: T0702
title: Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently
batch: 308
state: merge-queue
priority: medium
owner: runtime-engineer
size: S
estimate_h: 5
actual_min: 449
progress: 100
branch: t0702-locks
worktree: ../koopa-rs-t0702-locks
sprint: 306
from_sprint: 303
depends: [T0676]
kind: code
phases: [study, design, code, unit]
---

## Brief

T0676 locks the file only for Micro Focus. For IBM, GnuCOBOL, Fujitsu, Hitachi, ACU and RM find what each manual says about a file open in another run, then use the same lock with the status the manual gives; GnuCOBOL may be measured. Never a silent loss.

From the final review of T0676: in a folder without write permission CLOSE now writes in place (before: status 30), so two runs of the other dialects can undo each other's changes there too.

## Time
- 2026-12-31 17:49 → 2026-12-31 18:08 runtime-engineer (code return, round 8) 19 min
- 2026-12-31 17:22 → 2026-12-31 17:47 runtime-engineer (unit suites) 25 min
- 2026-12-31 17:12 → 2026-12-31 17:22 runtime-engineer (code return, round 5) 10 min
- 2026-12-31 16:38 → 2026-12-31 17:12 runtime-engineer (code of the record lengths design) 34 min
- 2026-12-31 16:20 → 2026-12-31 16:35 internal-designer (design round 4)
- 2026-12-31 15:36 → 2026-12-31 16:10 internal-designer (design round 3, with a restart of the session) 
- 2026-12-31 12:55 → 2026-12-31 15:30 runtime-engineer (merge main and tomorrow, then the gate) 155 min, most of them waiting for the pool
- 2026-12-30 17:16 → 2026-12-30 17:46 runtime-engineer (CBL_OPEN_FILE, after review 3) 30 min, about 22 of them waiting for local-run.sh
- 2026-12-30 17:06 → 2026-12-30 17:14 runtime-engineer (review 2 of the code) 8 min
- 2026-12-30 16:14 → 2026-12-30 17:03 runtime-engineer (review 1 of the code) 49 min, about 35 of them waiting for local-run.sh
- 2026-12-30 14:12 → 2026-12-30 16:09 runtime-engineer (code), without the stop from 15:20 to 15:59: 78 min
- 2026-12-30 14:02 → 2026-12-30 14:11 internal-designer (design, return 1) 9 min
- 2026-12-30 13:24 → 2026-12-30 13:56 internal-designer (design) 32 min

## Log
- 2026-12-31 16:35 internal-designer: design round 4 at 9267cb9ba: message and advice per case, printed by the rule and done on existing files (selfcheck/T0702-logs/design4-*.log); FBR-220 to 224 new, 224 is the defect of T1302; guide texts and Affected say who ran right before.
- 2026-12-31 16:10 internal-designer: design round 3 at a8c82df1b, after the return of the code: page section "Two SELECTs with other record lengths", rows FBR-193 and 202 changed, 208 to 219 new. 39 for IBM and ISO:1985 whenever the length differs, also INPUT beside INPUT; GC ends the run; exempt: OUTPUT beside INPUT, and GC indexed with records of several lengths in both. Texts for guide, compatibility and evidence: selfcheck/T0702-guide-texts.md. Trials: scratch-moved/T0702/design5, logs selfcheck/T0702-logs/design3-*.log. Code by my count 3 h.
- 2026-12-30 17:46 runtime-engineer: after review 3 (pass by reading): CBL_OPEN_FILE gives the lock back after a failed open and at the close of the handle which writes (FBR-206), guide rows, Known limits. This code was written after the version which the review read; that one is review3-passed.patch in the scratch folder.
- 2026-12-30 17:14 runtime-engineer: review 2 of the code answered, points 1 to 3, P18, P19; rows FBR-203 to 205. In Rust a run has one lock on each mark now, as in Java. review1.patch renewed (the one before: review1-round1.patch).
- 2026-12-30 16:26 runtime-engineer: review 1 of the code answered, written and not committed (no machine): scratch T0702/code/review1.patch on de0472b73, the same in the worktree. The missing dimensions were the state of the lock after a failed OPEN or a CLOSE, the version of MF, and the name of the file. Rows FBR-195 to 202, 159 and 046; selfcheck/T1209-matrix.tsv. Java tried here (java-review1.log); Rust and the tests compile without a warning, docs tests green, none of the new tests run.
- 2026-12-30 16:07 runtime-engineer: no machine until tomorrow. Precheck of 89c06be75 (selfcheck/T0702-logs/precheck-89c06be75.log): two_runs 148/148, results, check, clippy, text ok; red: design_cases (measured: without a file first; edition of HRCLRHCALL1M) and `the_runtime_uses_these_of_java_lang` (a class name of Java more in my wait for Windows). Both corrected, not run in the pool yet. Commit 1 alone: green (commit-1-dc0e798ab.log).
- 2026-12-30 16:07 runtime-engineer: the endless program (GC-Relative): no lock and no second run. My case program read ACCEPT behind the end of its input, where GnuCOBOL leaves the item as it was, so it did the last step for ever after its test had failed. Corrected twice: it ends with its input, and `Session` ends its run when it is dropped. 0 left over after the next run on that machine.
- 2026-12-30 16:07 runtime-engineer: local-run.sh docs was green for nothing here until 15:20: its test binary was that of koopa-rs-t1145-any-length, whose tables it read (strings of the binary). The copied build folder keeps builds of other worktrees. `touch crates/cobaltite-rules/tests/*.rs` forces a new one.
- 2026-12-30 15:02 runtime-engineer: process 2534563 on i-028999688ff54d86c was mine and is ended, 100 others of the same kind before it: the case program of a failed test looped at ACCEPT, as GnuCOBOL leaves the item at the end of the input. No lock was waited for. The program ends with its input now, and a session ends its run when its test fails. Commit 1 made, tested alone next.
- 2026-12-30 14:28 runtime-engineer: main merged; Rust and Java of T0702 written, tests in two_runs/dialects.rs; first build in the pool. MADE stays for the order of the keys only: without it the order of duplicates is wrong where the file has its orders (FBR-184, tried: scratch T0702/code/MADE.cbl).
- 2026-12-30 13:53 internal-designer: design of T0702 and T1209 in t0702-locks: design/files-between-runs.md (two sections "Other dialects"), rows FBR-052 and FBR-140 to 180, evidence `other-dialects-two-runs`. Trials: selfcheck/T0702-logs/design-*.log. Code by my count 5 h for T0702, 2 h for T1209.
- 2026-12-30 13:10 task-investigator: study: true in main (GC and IBM lose the first update). ACU, RM, Fujitsu and Hitachi do not run such programs: nothing to do. studies/T0702.md; D1 to D3 wait for the PM; 3.5 h and 1.5 h.

- 2026-12-26 17:45 pm: created from the report of T0676.

## For the code (beside the page and the rows)

Two commits: 1. T0702 (FBR-140 to 148, 159 to 180), 2. T1209 (FBR-151 to 158, 181 to 188). Each stands alone.

**Which row is tested where** (each `defect` row has its test in the commit of its rule, and becomes `ok`):

| Rows | Test |
| --- | --- |
| 140 to 143, 148 | commit 1, `two_runs.rs`: the modes test with the dialects; first run by `run`, the second in the three ways |
| 144 | commit 1, the updates test: every way beside every way |
| 145, 146, 147 | commit 1 with `run`; compiled and Java beside each other: cases of batch 303 |
| 149, 150 | commit 1: one run, in the three ways: they must not change |
| 159, 160, 171, 172, 173, 174, 175, 176 (`run` alone has the functions), 177 | commit 1, three ways |
| 161, 162 | commit 1: `run`, compiled (GC and ISO:1985), Java |
| 163 (kill) | commit 1 with each way after itself; each after each: batch 303 |
| 164 (Windows) | commit 1, `#[cfg(windows)]`, runs on GitHub only; batch 303 reads that run |
| 165, 166, 168, 170 | commit 1, `#[cfg(unix)]`, three ways |
| 167, 169, 179, 180 | commit 1 with `run`: they must not change; 180 by the tests there are, named in the row |
| 178 | commit 1 with `run` |
| 151 to 158, 181 to 188 | commit 2, three ways; 187 `run` |

- **Tests** in `two_runs.rs`; compiled and Java from `ways()`. `modes_of_two_runs…` with the dialects as a parameter is FBR-140 to 143, `updates_of_two_runs…` FBR-144; `other_dialects_are_as_before` becomes the test of FBR-052 with a SEQUENTIAL file. T1209: one program which takes its steps from ACCEPT, as `~/.cobaltite/scratch-moved/T0702/design/t/OPSI.cbl` and `seq.py`. Unit tests of `keyed.rs`: store joined by OUTPUT, its stamp, other keys.
- **Tests on main which will change**: `other_dialects_are_as_before` alone, by search for `"GC"`, `"IBM` and `"ISO` in `two_runs*.rs`. `something_else_with_the_name…` and `changes_which_cannot_be_read…` have GC with one run each: as before.
- **Doubtful conditions for the build with MUT**: the second `refused_by_side_file`; `microFocus` before `unlocked != null` in Java; the stamp after a joined OUTPUT; OUTPUT joins a writer only; the list MADE and its stamp; the order of the keys on a join; `with_one_store` for indexed only; the retry on Windows (only there).
- **Guide**, en, zh, ja: `docs/using/other-results.md`, a new section and a line in its table (who, old, new, message, what to do) with the program of `design/t/BUSY.cbl`, which asks for 61 or 93; `input/README.md` "A record which another file of the run deleted" (now indexed files of IBM and ISO too), the OpenTP1 line "A program of another dialect … does not look at the lock" (true for sequential files only), and the heading "Files which another run has open (Micro Focus)" gets a link to the new section; `dialects/compatibility/execution.md` "Programs of other dialects make no lock and look at none"; `dialects/compatibility/README.md`, a line for GC, IBM and ISO:1985 beside the one of Micro Focus, in the version tables too.

**Affected** (programs which run today):

| Program | Today | Then | What to do |
| --- | --- | --- | --- |
| Two runs at once on one relative or indexed file, one of them writes; GC, IBM, ISO:1985 | both 00, a change can be lost | 61, 93, or the run ends | Run them one after the other, or ask for the status and start again later |
| A reader (list, report) beside a run which updates | 00 | the same | the same; for GC indexed cobc lets it read |
| `CALL "SYSTEM"` of a second run while the file is open: not affected, GC, IBM and ISO:1985 stop at the CALL (design-today-system.log) | | | |
| One run, two SELECTs with other record lengths on a relative file, both only read, or only the one which fits the file writes; GC, IBM, ISO:1985 | ran right | 39 for the second; GC: the run ends | the record with which the file was made in both |
| The same, the other one writes, or both | 00, and CLOSE spoils the file | the same | the same |
| The same, indexed, IBM and ISO:1985 | 39, or 00 with parts of records, by the size of the file | always 39 | the same |
| The same, indexed, GC | the same | the run ends, also where the program asks for 39 | the same |
| No FILE STATUS and no USE | goes on | ends with exit code 3 | FILE STATUS |
| SORT USING or GIVING of such a file | sorts | GC: SORT-RETURN 16; IBM, ISO:1985: ends | the same |
| Folder in which no file can be made, file opened to be written | no word | one warning, the results as today | rights for the folder |
| One run, two SELECTs on an indexed file, IBM and ISO:1985 | the other one's change is lost, old records are read | both are kept and seen at once; WRITE of a key which the other wrote: 22 | nothing |
| IBM and ISO:1985: two SELECTs with other keys (not their order, not DUPLICATES) or another record length, both open, one of them can write | 00 | 39 for the second, also if the first is the wrong one; one which is open alone 00 as today | the same keys and length in both |
| IBM and ISO:1985: OPEN OUTPUT of an indexed file which another SELECT has open to write | its CLOSE put the old records back | it is emptied for both | CLOSE first |
| A program of MF opens a relative or indexed file which a GC, IBM or ISO:1985 program of its run has open, `run` and compiled | 00 | 9/065, as in Java | CLOSE before the CALL |
| The same, sequential access, record deleted by the other SELECT | 00, lost | UFI028 stops the run | `--unspecified UFI028=unguaranteed` (23) |
| A program of MF level 10 or older, COBOL 3.2, Object COBOL 4.1 opens such a file of its caller, not both INPUT; run and compiled | 00 | the point UFI024 stops the run | CLOSE before the CALL, or `--unspecified UFI024=unguaranteed` |
| A program which converts a file: F INPUT, OPEN OUTPUT G with other keys or length | 00 | 00 | nothing |
| One run, two SELECTs by two hard links of one file; relative GC, IBM, ISO:1985, indexed IBM, ISO:1985 | the last CLOSE won | both changes kept | nothing |
| MF: a second CBL_OPEN_FILE of one run to write a file which it and another run read | run, compiled: the run stopped; Java: 14657 | 14657 where the other run denies writing, else the run stops | close the file in the other run first |
| MF: CBL_OPEN_FILE to read, after a writing handle of another run failed or was closed | denied, or the run stopped | opened | nothing |
| A program of MF copies or deletes a file which a GC or IBM program of its run has open | done | UCA060, UCA056, UFI069 | CLOSE first |

## Tomorrow, one command

Merges main without a commit, puts review1.patch on it (tried here in another worktree), tests all of it:

```
C=~/.cobaltite/scratch-moved/T0702/code; $C/merge.sh && $C/run.sh tomorrow.log "$(cat $C/tomorrow.sh)"; cat $C/tomorrow.log
```

Expected: two_runs 161 passed. New: T0702 `an_open_which_fails_keeps_no_reader_out_ufi024`, `an_older_version_keeps_the_file_alone_ufi024_fhmusr_6_2_2`, `an_older_version_of_micro_focus_beside_a_file_of_its_run_ufi024`, `sort_with_a_file_of_another_run_and_a_use_procedure`, `a_shared_file_which_micro_focus_changed_and_left_open_hrlhlhpdfa07`; T1209 `a_file_which_is_converted`, `an_open_with_other_keys_keeps_no_reader_out_ix_11`, `two_hard_links_in_one_run_sc23_6855_02_ix_33`, `a_reader_in_sequence_finds_the_changes_ix_33`, `every_pair_of_opens_in_one_run_ix_11_xvii_75`; from review 2 `a_hard_link_to_write_beside_another_reader`, `a_second_handle_of_a_byte_stream_file_beside_another_run_hrclrhcall3g`, `a_handle_which_failed_or_is_closed_keeps_no_reader_out_hrclrhcall3g`, in cobaltite-runtime `a_lost_lock_is_not_had_again`, `asked_whether_another_one_has_it_too`, `a_lost_lock_keeps_the_run_out`, in cobaltite-java `a_lock_which_was_lost_and_one_which_another_run_has_too`.

Green: commit the merge and then the correction, tomorrow.log to selfcheck/T0702-logs/tests.log, precheck once (precheck.log), `gate.py submit T0702 code`, `gate.py submit T1209 code`. Then the run of GitHub for Windows: `an_open_beside_another_run_ends_soon_on_windows`, `a_killed_run_keeps_nobody_out`, and the lock given back (FBR-159); FBR-164 is `no-test` until then.

## Result
- 2026-12-31 18:08 return of code round 8 answered at 8d79726df8: the new example is LENGTHEN; a name found twice in a guide page fails the test (apps/cobaltite-cli/tests/only). Raw output appended to selfcheck/T0702-logs. Code submitted.
- 2026-12-31 17:47 unit run at a5e1c8d7bc: 26 suites of tests-for.py, ONE red, guide_on_the_number_of_a_group_lrm_p141 (the OLD-FILE of our guide example was taken for the conversion example of another section). 6895b9a6b3 renames the files of the example (en, zh, ja); the test is green there. selfcheck/T0702-logs/unit.log is the raw output of both runs. Code submitted again. Auto mode blocked one command of mine which would have taken the red lines out of the logs; it did not run.
- 2026-12-31 17:22 return of code round 5 answered at 52ac226b4: guide row for indexed files with several lengths (en, zh, ja), tests for two record descriptions, all pairs, both names, the fitting size; rows 193, 216, 217 corrected; design sentence on GnuCOBOL relative. precheck against daa745487 ok.
- 2026-12-31 17:12 code of design 9267cb9ba at daa745487 (t0702-locks): aab1e7504 merge main (0149f85d0), 1e8e5476f the rule of record lengths (described_otherwise, Java describedOtherwise), rows FBR-193, 202, 208 to 223 with tests, guide with message and program; daa745487 two older tests which read a relative file by two lengths, zh/ja spacing. precheck against 0149f85d0 ok (selfcheck/T0702-logs/precheck.log): two_runs 170/0, interp lib+gnucobol 82/0, java 30/0, runtime 298/0, rules 46/0. FBR-224 stays defect without a test (Known limits).
- 2026-12-31 15:30 code at 461123eb7 (t0702-locks): abe6875e9 merge main, de4b73611 review 1 answered, 461123eb7 takes out a reading by the other SELECT's record length which no design row had; FBR-202, design and guide (en, zh, ja) tell 39 for a longer record as alone. precheck against b5e9126f3 ok (selfcheck/T0702-logs/precheck.log): two_runs 161/0, runtime 298/0, java 30/0, rules 46/0.
- Open: the run of GitHub for Windows (FBR-164 no-test). Relative file, G with a longer record: 39 alone, 00 beside F (FBR-193, as before). precheck notes "yes, but shows no call of it" for FBR-151 to 204 (they call through helpers).
- 2026-12-30 17:03 review 1 of the code answered, not committed: review1.patch (T0702 and T1209 together); waits for "Tomorrow, one command".
- 2026-12-30 16:09 code: 9aa24482b (T0702), de0472b73 (T1209) in t0702-locks; not handed over: the correction of two red tests was not run in the pool, main is not merged. Blocked by: no machine. Next: "Tomorrow, one command".
- 2026-12-30 14:11 design after review 1: ea11c1444; reply to each point: OUTPUT 1 → FBR-154, 155, 181, 182; 39 → "With what it is compared", FBR-156, 183 to 188; 9/065 → FBR-161; Windows → FBR-164; tests → table "Which row is tested where".
- 2026-12-30 13:56 design handed over: b049c0aee in t0702-locks; FBR-140 to 180; selfcheck/T0702-design.tsv whole. For the PM: one store and never 93 inside a run (IBM); 39 for a second SELECT with other keys; the retry of 0.2 s on Windows.
- 2026-12-30 pm: decisions: D1 61 as for the other files; D2 93 (SHAREOPTIONS 1); D3 the run ends with a message.
- 2026-12-30 14:15 pm: choices confirmed: IBM never 93 inside one run; Windows retries OPEN for 0.2 s. NOT confirmed without the review: 39 for a second SELECT with other keys (would stop programs that run right today): the review looks for the page; without one it goes on as today and is told.
- 2026-12-30 14:25 pm: 2b (39 for the only SELECT open): the same answer as the SELECT gets today in a run of its own on that file with its recorded keys: if that is 39, 39 here too; if it is 00 today, only while another SELECT is open. The review checks which.
