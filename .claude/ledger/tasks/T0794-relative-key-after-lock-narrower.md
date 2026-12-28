---
id: T0794
title: Micro Focus - UFI037 (RELATIVE KEY after 9/068) asks only where the item is used, not at the READ
short: 相对键的疑点
state: review
worktree: ../koopa-rs-t0794-relative-key-doubt
branch: t0794-relative-key-doubt
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 95
depends: [T0672]
claims: [record_locks.rs, unspecified marks]
commits: [e0f37c5c4, 10ab2a01b, b84877ecd]
---

## Brief

By default a READ NEXT loop over a relative file with a RELATIVE KEY stops at a locked record, although most such loops never look at the key then. Mark the item as doubtful and refuse where it is read, as `mark_accepted` does, until something sets it. Tests for both; guide in three languages.

## Time

- 2026-12-29 00:49 → 01:25 runtime-engineer (design only, beside T0859)
- 2026-12-29 02:38 → 02:52 runtime-engineer (code and tests, nothing built)
- 2026-12-29 03:45 → 06:47 runtime-engineer (beside T0859 until 04:40; 127 min from there)

## Log

- 2026-12-27 03:47 pm: created from the second review of T0672.

- 2026-12-29 02:40 runtime-engineer: design in Notes, case table in the worktree; no code; goes on after T0859.

- 2026-12-29 02:52 runtime-engineer: code, tests, docs and case table written in the worktree, uncommitted. Nothing compiled or run: waits for a machine, after T0859.

## Result

Not tested yet. As designed in Notes, with these choices:

- `Marks::locked` (runtime), `followed_numbers`, `follows_number`, `number_uses` (IR undefined.rs), marked in interp files.rs, native lib.rs (`cbl_follow_number`), Java `Cobol.lockedKey`.
- A program with a statement for the screen, messages, XML, JSON, CICS, DLI, INVOKE or USE FOR DEBUGGING is not followed at all, also if that statement does not name the key: its READ is refused as today.
- An address of a LINKAGE item in the run counts only if a CALL passes the key, or an item before it in its record, BY REFERENCE.
- Tests: mf_record_locks/relative_key.rs (cases for run, Java and compiled), cases.rs, compile.rs, two_runs.rs, sql/cases.rs, unit test in runtime undefined.rs.
- To do with a machine: merge T0859 and main; link the table from design/unknown-contents.md and write the rule there, FBR-071 to "refused at the use"; compile; run the tests; precheck; inventory lines again.

## Notes for others

Design, by reading the code on 6f3b5353c; no code written. Case table: design/cases/relative-key-after-lock.tsv in the worktree (not committed, all rows no-test).

- A new cause in `Marks` (item, file name) whose use asks UFI037 with the policy, as `Cause::Opened` does for UFI040. `forget_reads` keeps it, `defines` clears it. Set only if the item has another number; an equal number never clears it. A group MOVE carries it like a mark of READ. Message: "{name} is used, but READ NEXT or PREVIOUS of the file {file} came to a locked record (9/068), and no page tells whether its RELATIVE KEY has the number of that record".
- `Program.followed_numbers`, computed in IR lower.rs before `watched`: the file is relative, can lock and has READ NEXT/PREVIOUS; the number is in own storage, without subscript, not in GLOBAL, EXTERNAL, LOCAL-STORAGE, RETURNING, a record area or storage whose address is taken; not touched by operations whose uses are not checked (screen, print, CICS, DLI, XML: `operation_places`, `special_operation_places`, `special_end_places` in hostfd.rs); no by-reference call while a program of the run takes the address of a LINKAGE item (`l.unknown.addressed`: check that it is there before lowering). All others stay refused at the READ.
- `used()` has to take the places of `file_uses` too (READ by key, START, non-sequential WRITE/REWRITE/DELETE, DEPENDING ON, ADVANCING, ASSIGN, LINAGE).
- `has_tracked`/`watched` include these numbers, which turns off inlining for the run. Java: the record of the number becomes an Area (areas.rs), own point constant beside `Undefined.point`. CANCEL has to `defines` the storage of the program in interp (`unload`) and native (`forget_program`).
- Places: interp files.rs:184-196, 494-542; native lib.rs:1618-1638, 1810-1850; record_locks.rs:107-116; KeyedFile.java:1304, CobolFile.java:830; emitter files.rs `declare_points_of_locks`, `read`, `locking_read`, undefined.rs `undefined_before` (returns early for READ).
- Tests that change: mf_record_locks/cases.rs:622, compile.rs:761, two_runs.rs `unsettled_locks_of_another_run_keyed…`; docs: unspecified-behaviour.md, compatibility/execution.md, using/input/README.md.

- pm 2026-12-29: three points left by the last review of T0859 are done here, first of all 1 (a change lost without a word): Review 3 of tasks/T0859-*.md, "May follow".

## State 2026-12-29 04:39

- e0f37c5c4 (the task) and the merge of T0859 8064e9fcd on it are committed. Before the merge: CLI two_runs 88, two_runs_sequences 1, compile 36, opentp1 101, unspecified 20, all green; the libraries without a failure but in two tests of mine, corrected and green since.
- Precheck of the merge: two line numbers of the inventory were wrong (UFI038, UFI039), corrected in the worktree, not committed; the rest of it was still running.
- Left: merge batch292; the three points "May follow" of review 4 of T0859, the warning first; precheck; review.
- Plan for the first: on the identity branch of `is_removed`, if this is the last file of the run with the records, it could write, `had_entries`, state B is 0 and no other run has the old file open: "not saved" warning and status 30. For the second: entries which were cut (length < `at`) are in the data file; test with a hard link to the side file, which is put back after the CLOSE.

## The points of review 4 of T0859

- A CLOSE of a run that is no user, whose side file was removed by something else and made anew by another run: status 30 and the "not saved" warning, if this run changed records and no state B is in the old header. `is_replaced`, FBR-101, a row in the guide (en, zh, ja).
- Last user killed before it removed the side file: a run which had read the entries goes on (`is_cut`), FBR-102. The test with a hard link to the side file, in each way and mixed.
- That test found a wrong result in Java alone, `00 old`: Java has one `RunRecords` for a path as long as something holds it, so a run which became a user again took its old ledger as current. Now each ledger has the time as a user in which it was read (`time`, `isOfUser`).
- Known limit in the design: on Windows Java has no identity of a file.
- Red without the change: both tests, in each way tried.

## Final (2026-12-29 06:47, b84877ecd, base f7cdd7a45 of batch292)

- Before the commit, on the merged tree: 1745 passed, 0 failed (two_runs_sequences, two_runs, opentp1, compile; rules, runtime, java whole); check without warnings.
- precheck of 10ab2a01b with tests: 886 passed, 0 failed; three line numbers of the inventory wrong, corrected in b84877ecd, whose precheck (--no-tests) is ok.
- Affected: no program that ran to its end before stops now. One that stopped at the READ goes on to the first use of the key, so the statements between are done. With a side file deleted from outside, CLOSE gives 30 and a warning. All in docs/using/input/README.md (en, zh, ja).
- Not run: golden (no grammar), NIST, Windows, cobaltite-gui.
- Notes for others: in Java, with IBM rules, a subscript of READ INTO in undefined bytes is not checked, run checks it.
