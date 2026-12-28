---
id: T0859
title: Micro Focus - a second SELECT of one keyed file can miss the changes of another run and read old records
short: 索引文件第二个 SELECT
state: ready-to-merge
worktree: ../koopa-rs-t0859-keyed-second-select
branch: t0859-keyed-second-select
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
actual_min: 244
started: 2026-12-29 00:01
finished:
commits: [6f3b5353c, f57ae3fc8, 0a6ccfad7, 16ac5a1d1, efcfe08e3, 81e78d49b, 2bf5d8621, 482c61eb9, 8064e9fcd]
updated: 2026-12-29 04:39
progress: 100
depends: [T0844]
claims: [cobaltite-runtime keyed.rs, KeyedFile.java, two_runs.rs]
---

## Brief

Wrong result (old record, status 00), in Rust and Java alike; found by reading in the review of c9dda8ef3, not run yet. F and G are two SELECTs of one relative or indexed file; run 2 opens it I-O with LOCK MODE AUTOMATIC and does a REWRITE.

- Case A: OPEN INPUT G (no SHARING), OPEN INPUT SHARING WITH ALL OTHER F, CLOSE G; after the REWRITE of run 2, READ F gives the old record. G made the records without a ledger and F joins them without setting one up (KeyedFile.java `load`: `other == null && kept.ledger == null`; keyed.rs:1606-1618, only for a new store).
- Case B: open F, open G, close F, reopen F, close G, then run 2 as above. F's ledger points at the removed side file, run 2 writes a new one.

First show both with failing tests in two_runs.rs (run, compiled, Java), with the manual page that says what a reader sees; then fix both sides. No data loss seen: the changes stay in the side file.

## Cases

"Red" = failed against the old runtime (batch 290) with the same tests; "guards" = passed there too. All in `two_runs.rs`, relative and indexed, run, compiled and Java, unless said otherwise.

| Case | Test | Old code |
| --- | --- | --- |
| A: G (INPUT, no clause), F (SHARING ALL OTHER), CLOSE G; B: F, G, CLOSE F, F, CLOSE G; every way beside every way; with the changes of a killed run beside the file | a_second_select_reads_the_changes_of_another_run | red |
| F closed, reopened, closed before G; F and G open at STOP RUN | a_second_select_leaves_nothing_beside_the_file | guards |
| Three descriptions: G F H, -G -F; F G, -F, H, -G; G twice | files_of_one_run_in_every_order (three, three-later, g-twice) | red |
| Three descriptions: F G H, -F -G | the same (three-g-last) | guards (not seen red) |
| INPUT closed last with a writer H in the run; both runs' changes in the data file | the same (writes, writes-again) | red (a lost update) |
| SHARING of the OPEN, of the SELECT, LOCK MODE; none: 9/065 | the same (select, lock-mode); leaves_nothing | red; guards |
| COMMIT, ROLLBACK, UNLOCK between; STOP RUN; CANCEL of the program with G; the other run killed | the same (frees, stop, cancel, killed) | red |
| Locks of a third file I-O for the other run, freed by COMMIT, ROLLBACK, UNLOCK, CLOSE, STOP RUN | a_record_locked_by_a_third_file | red |
| Varying records; alternate key with duplicates | a_second_select_reads_varying_records_and_alternate_keys | red (alternate in Java: not reached there) |
| The other run was first; the side file cannot be made | a_second_select_beside_a_run_which_was_first_or_without_locks | guards |
| G with longer records: refused after a change; remedy of the guide | a_second_select_beside_one_with_longer_records | red (001old) in all three |
| Three runs, UFI025 or 9/065 | extend_beside_two_readers | red |
| The look at the marks waits for the gate | one_path.rs the_look_for_marks_waits_for_the_gate_ufi025 | guards |

The runner stops a test after its first failures, so not each row was seen red in each way. Seen in run, compiled and Java: A (indexed), A and B with varying records (relative and indexed), longer records, the three runs' order in at least one way. The others: at least in run; B with fixed relative records only through the varying ones.

Does not apply:
- Sequential files: no records in memory together, each READ goes to the disk.
- Writer in the run beside G: 9/065 (told versions); COBOL 3.2, Object COBOL 4.1, up to level 10: no locks for records, so I-O has the file alone (9/065, seen in all three ways).
- Full disk: the same CLOSE as in a_full_disk_at_close_leaves_the_changes_of_a_keyed_file. Hard links: records are not together. OPTIONAL file which is not there: no records.
- Order of locks: only the gate of the joined side file is taken, no second one. A failure in the middle is an internal error, as the OPEN has looked at the file under the lock before.

## Time

- 2026-12-29 00:01 → 00:48 runtime-engineer (47 min)
- 2026-12-29 01:00 → 02:40 runtime-engineer (100 min, returns 1 and 2)
- 2026-12-29 02:58 → 03:44 runtime-engineer (46 min, correction after review 2)
- 2026-12-29 03:48 → 04:39 runtime-engineer (51 min, return 3; T0794 ran beside it)

## Log

- 2026-12-28 22:22 pm: created from the review of c9dda8ef3 (batch 290). Not part of batch 290.

- 2026-12-28 22:49 pm: also from the review of T0844: three runs, INPUT without a clause + INPUT SHARING ALL OTHER + EXTEND SHARING ALL OTHER: the last gets the UFI025 refusal where the table gives 9/065 because of the first (.cobaltite-reads is not looked at).

- 2026-12-28 23:11 pm: tests to add here, from the last review of T0844: F and G left open at STOP RUN; F closed, reopened and closed before G; a unit test which holds the gate and checks that the look at the marks waits.

- 2026-12-29 00:18 runtime-engineer: new tests red in run, compiled and Java for case A and B (001old instead of 001new, also with the changes of a killed run beside the file) and for the three runs (UFI025 instead of 9/065); fix written in keyed.rs, one_path.rs, KeyedFile.java, CobolFile.java (these two and docs are beyond the claims; no running task claims them, looked at 00:18). Pool machine i-07ff7ea71a070f35c, own ~/src-t0859, ~/t-t0859.
- 2026-12-29 00:18 runtime-engineer: the new tests are green in all pairs. The session scratchpad is shared: T0853 and I both wrote p.sh there, so one filtered two_runs run of mine went to its machine i-062e733718aeab4a7 in ~/t0853; it had ended when I went to stop it.

- 2026-12-29 00:42 runtime-engineer: case table by cases.md; four tests more, all green with the fix, three of them red with the old runtime.

- 2026-12-29 00:52 rules-reviewer: RETURN (first round, 6f3b5353c; by reading, not run). (1) Java CobolFile.java:4101 `join` takes the RunRecords in JOINED which only G's ledger holds, also when another run has removed the side file: F reads old records, status 00. Run 1 (Java): OPEN INPUT SHARING ALL F, OPEN INPUT G; run 3: OPEN INPUT SHARING ALL; run 1: CLOSE F; run 3: CLOSE; run 1: OPEN F again, CLOSE G; run 2: I-O REWRITE, CLOSE; run 1: READ F. Rust joins anew (Moves). (2) Longer records, G first: the refusal is not needed (keyed.rs:994, KeyedFile.java:554 take the length of the store and not of F); CLOSE F without a READ gives 30 and "changes are lost" for an INPUT file; G opened again, CLOSE F, OPEN F is "internal error" in Rust and 00 in Java. (3) "they are gone" is reached when the side file is removed by hand. EXTEND 9/065: supported by table 2 of HRLHLHPDFA07. Gates: one at a time, no two orders.

- 2026-12-29 02:40 runtime-engineer: blocked, waits for a machine named by the PM; what is left is under "Correction after review 2".
- 2026-12-29 03:44 runtime-engineer: correction after review 2 committed as 81e78d49b, lines of the inventory as 2bf5d8621; state review.

## Result

Commits 6f3b5353c, f57ae3fc8 and the merge of main 0a6ccfad7 on t0859-keyed-second-select. Case table: design/cases/files-between-runs.tsv, FBR-070 and FBR-076 to FBR-097.

- An OPEN which joins records without a side file, or with one which this run read alone or has left, reads the changes from the side file which it has joined (`Joins` in keyed.rs and KeyedFile.java). With a third file open I-O the change of the other run was lost before, not only read late.
- Return 1: Java `join` joins anew where another run has removed the side file (`ofThisRun`, `isRemoved` in CobolFile.java).
- Return 2 to 4: two SELECTs of a relative file with different record lengths read by their own description; no refusal, no 30 at CLOSE. A writer of another length than the reader before looks at the data file first (39 if it does not fit).
- Return 5: "they are gone, as something else removed the file" is a normal refusal of the OPEN, with a test and a row in the guide.
- EXTEND SHARING beside a run which shares with readers only: 9/065 and not UFI025.
- Generated orders: apps/cobaltite-cli/tests/two_runs_sequences.rs, about 50 s in the normal test; COBALTITE_SEQUENCE_STEPS, COBALTITE_SEQUENCES, COBALTITE_SEQUENCE_SEED for more. Red with the old Java `join` in the order of the return (relative and indexed, `00 old`), and with 6f3b5353c in the orders with longer records. Only run and Java; compiled programs have the runtime of run and are in two_runs.rs.
- Tests before the merge of main (which has no code of the product): runtime, java, rules, interp, CLI two_runs, compile, unspecified: 3249 passed, 0 failed.
- Long run of f57ae3fc8: 252,224 sequences (all 52,224 of up to 4 turns, 200,000 by the seed 859), 0 failed; its generator could not make the two orders of review 2.
- Not run: golden, NIST, Windows, cobaltite-gui, speed.

Correction after review 2 (81e78d49b, 2bf5d8621 on efcfe08e3):

- Sequences: 27,890 (16,776 = all of up to 3 turns, 11,114 by the seed 859), 0 failed; the same code, merged with 566d72cbb without a commit. The long run (4 turns, 200,000) was not repeated with the new generator.
- Tests of that merged tree (runtime, java, rules, interp, CLI two_runs, compile, unspecified, two_runs_sequences): 3288 passed, 2 failed, both in design_cases (form of the case tables). On the tree of the commit design_cases 4/4, manual_pages 3/3, two_runs 88/88.
- precheck of 81e78d49b against e44882aa6: all ok but three line numbers of the inventory, with tests 344 passed, 0 failed. Of 2bf5d8621 (--no-tests): ok.
- The merge with 566d72cbb is not committed: five case tables of batch 291 are in the old form, and nothing links giving.tsv, until 247fa695b is merged. Two tables of this base (opentp1-files-between-runs, mf-record-locks-between-processes) are taken from 247fa695b as they are there.
- Open, seen once: in one run of two_runs on a loaded machine (load about 80) compiled programs of `sequential_file_of_a_run_which_was_first_hrlhlhpdf209_hrlhlhpdfa07` ended by a signal. Kernel log at 18:27:50 UTC: three programs `program`, segfault at ip 0. Three runs which had held the file for 17 to 19 s failed at their end, and one second run had no exit code. No out-of-memory kill. The test passed in 8 later runs. Cause not found; the change does not touch sequential files.
- Not run: golden (no grammar), NIST, Windows, cobaltite-gui, speed.

For design/files-between-runs.md: a run can read a relative file by several record lengths; the ledger takes the description of the header it finds, if one of the open descriptions has it. In Java a side file which is only held (no member) is looked at again before it is joined: gone, marked 'x' or another file key means a new join.

## Review 2 (RETURN, 0a6ccfad7, code f57ae3fc8)

Orders and random search: ~/.cobaltite/patches/batch291/t0859-review2/ (drv.py beside a `cobaltite` binary: `drv.py stale-desc stale-desc-kill gone-by-run`; fuzz.py). F, G, H have 3-character data, L has 7; H LOCK MODE AUTOMATIC; ALL = INPUT SHARING WITH ALL OTHER. Relative files.
Before the merge:
1. runtime/src/keyed.rs:1588, :1683: run writes the wrong record length into the header of the side file: the ledger's description is corrected only if `store.largest` differs from the writer's length; Java sets it at every OPEN that is not INPUT (KeyedFile.java:1175-1178). Run 1: OPEN INPUT F, L ALL, G ALL, CLOSE F, CLOSE L, OPEN I-O H, REWRITE H. Run 2: OPEN I-O H -> exit 3 "describes the records in another way"; Java 00. A kill after the REWRITE leaves the change stuck.
2. keyed.rs:947-949, KeyedFile.java:718-720: a valid OPEN is refused with "they are gone, as something else removed the file". A reader without a clause is no member, so the last CLOSE of another run saves the changes and removes the side file. Run 2: OPEN F ALL, OPEN I-O H, REWRITE, CLOSE H. Run 1: OPEN INPUT G. Run 2: CLOSE F. Run 1: OPEN F ALL -> exit 3. Suggestion: if the data file is no longer in the old state of the ledger, begin anew from it; refuse only if it still is.
3. two_runs_sequences.rs:477, :600: the generator makes neither order (one kind for each description, runs 2 and 3 have one description). Both into `known()`; a description can change its kind; two descriptions for the second run. Guide row in three languages if its meaning changes.
May follow:
4. KSS-013 to 019 say compiled `yes`; their test runs only run and Java. `known()` compiled too.
5. two_runs_sequences.rs:633-643: the test stops after 50 s and passes when not all orders of 3 turns were done: fail or say so.
6. Result: "LONGRUN" placeholder; no counts for 0a6ccfad7.
Points of the first review: met. With e44882aa6: no conflicts, fits by reading.

## Correction after review 2 (81e78d49b, 2bf5d8621)

Branch at efcfe08e3: e44882aa6 and 01434891b (T0873, which has design/files-between-runs.md) are merged.

- Two rules in design/files-between-runs.md, "Who uses the side file, and whose description it has", and run and Java from them:
  1. A user is a run with a `Member`. What a run knows of the side file counts only while it is one; when it becomes one again and the data file has another state, it begins with the data file. Refused as gone only if the data file still has the old state.
  2. The header has the description of the file which writes the first entry (`record_change`, `recordChange`).
- A third defect from rule 1, in run, compiled and Java, relative and indexed (FBR-097): the CLOSE of a file that is no user any more wrote the data file again and removed the side file by its name, also that of a third run, which then read old records with 00. It does nothing now where the side file which it knows was removed (`is_removed`, `wasRemoved`).
- Generator: every way to open for each description of the first run, two descriptions in the second, longer orders, a writer without a change (`all_kinds`); four known orders more; known orders with compiled programs too; all orders of up to 3 turns are always done, the limit of time is only for those by the seed.
- Tested on i-039d74b59e1fcab2b, only two_runs_sequences: old code red for the four orders; corrected code green, 16,776 sequences (all of up to 3 turns) and the known orders in three ways. The seed part did not run (building the native runtime used the 50 s; the limit begins after it now, not run since).
- Still to run: two_runs_sequences with the seed, once long (COBALTITE_SEQUENCE_STEPS=4 COBALTITE_SEQUENCES=200000, 23 min on a shared c6a.8xlarge); runtime, java, rules (design_cases, manual_pages), interp; CLI two_runs, compile, unspecified; merge main; precheck.sh. Then commit.

## Review 2 (RETURN)

T0859 RETURN (81e78d49b, 2bf5d8621). Read only, nothing was run. One point must change; I found no order that loses or doubles a record without a word, apart from the crash window in 3.

Must change:
1. A valid OPEN is refused (exit 3, "they are gone, as something else removed the file") when the changes leave the data file as it was, e.g. REWRITE of an unchanged record, or a change and its reversal. `crates/cobaltite-runtime/src/keyed.rs:942-954` and `crates/cobaltite-java/src/KeyedFile.java:718-732` take "same length and checksum" to mean "not saved yet". But the last user has saved the same bytes and rightly removed the side file.
   - Order, relative file, 1 record "old": run 2 OPEN F ALL, OPEN I-O H, REWRITE H with "old", CLOSE H; run 1 OPEN INPUT G; run 2 CLOSE F; run 1 OPEN F ALL gives exit 3 instead of 00. This is known order FBR-096 with an equal value. Indexed files escape: the new stamp gives a new store.
   - Suggestion: look for `x` in the old side file, still open in the ledger (`Side::Own` as well as `Shared`). If it is there, begin with the data file; refuse only without it. FBR-086 (removed from outside) has no `x`, so it stays refused.
   - The same wrong rule is in `design/files-between-runs.md:82` and the comment at `keyed.rs:953`.
2. The generator cannot find this: `apps/cobaltite-cli/tests/two_runs_sequences.rs:428` gives every change a new value. Add this order to `known()`, let values repeat by chance (also "old"), and add a case row.

May follow:
3. Crash window: a last user killed between removing the side file and writing `x` (`keyed.rs:1183-1184`, `KeyedFile.java:1607-1608`). The later CLOSE of G does not see the removal (`keyed.rs:1173`, `KeyedFile.java:1598`) and can delete a third run's new side file by name, as in FBR-097. Comparing file identity too would close it; Java's `isRemoved` already does.
4. Rust and Java are mixed in one order only in the seed part, which can be 0 sequences on a slow machine and still pass (`two_runs_sequences.rs:681, 736`). Run `known()` with mixed ways, or fail at 0.

Checked by reading, no other finding: review 2 points 1 to 3 are met; membership is taken before the data file is read, and saving and joining are both under the gate; header, entries and first-writer description agree in Rust and Java; the expected results come from an independent model; the guide row is in en, zh and ja.

## Correction after review 3 (8064e9fcd)

- 1: `is_saved` / `isSaved`: the side file which the run still holds open tells whether its changes are in the data file, by the `x` or by state B in its header. Then the run begins with the data file, also if that has the bytes of before. Without either the OPEN is refused as before (FBR-086).
- 2: `Step::Back` (REWRITE with "old") in the orders by chance; two known orders (no change; change and reversal), FBR-098.
- 3: `is_removed` / `wasRemoved` also compare the identity of the file, if the run is no user. Test with the mark taken away, as after a kill between removing and marking: FBR-099, FBR-100.
- 4: known orders run in each way, and with run and Java mixed both ways round; at least 500 orders by the seed are always done, else the test fails.
- 247fa695b is merged (482c61eb9).
- precheck of 8064e9fcd against b0df4649a (main): ok; 373 passed, 0 failed. 40,000 more orders by the seed 860: 0 failed.
- Red with the old code: both known orders in every way and mixed (refused OPEN), and FBR-099 (`00 old`).
- Green: runtime, java, rules, interp without a failure; CLI two_runs 88, two_runs_sequences 2, compile 35, opentp1 101, unspecified 20; design_cases 4, manual_pages 3.

## Review 3 (PASS)

T0859 PASS at 8064e9fcd (tip unchanged at 04:32), provided precheck ends clean. By reading only; I ran nothing, and the counts are the author's.

All four points of Review 3 are closed, in Rust and Java alike:
1. False refusal: `is_saved` / `isSaved` asks the old side file for the `x`, or for state B equal to the present data. Both `Side::Own` and `Shared` are covered. The design text and code comments are corrected.
2. Generator: `Back` steps, two known orders and FBR-098. The author reports both orders red on the old code.
3. Crash window: `is_removed` / `wasRemoved` also compare file identity when the run is no user. FBR-099 and FBR-100 test it on UNIX.
4. Known orders also run with run and Java mixed, both ways round. At least 500 seed orders are done, or the test fails.

docs/using: no change needed. The false refusal came with this branch, and the "they are gone" row stays right in en, zh and ja for a side file deleted from outside.

May follow (rare; neither happens in normal use):
- New with this correction: a loss without a word after outside deletion. Run 1 REWRITEs through H, closes H, opens G INPUT, closes F; someone deletes the side file; run 3 opens F ALL and makes a new one; run 1 closes G. `keyed.rs:1173` and `KeyedFile.java:1598` now skip the save silently, where the change was saved before. Suggestion: on the identity branch skip silently only if `had_entries` is false or state B is set, else give the "not saved" warning.
- Last user killed after replacing the data file and before removing the side file: a third run's OPEN then cuts the entries (`begin_again`). Run 1, still holding G, has `at` behind the end, so its next READ G stops with an error (`run_records.rs:553`, `CobolFile.java:4396`). It is loud and loses nothing, but a valid program stops. No case row has this order.
- On Windows, Java has no file identity (`fileKey` is null), so there point 3 rests on the `x` alone. Known limits in `design/files-between-runs.md` could say so.
