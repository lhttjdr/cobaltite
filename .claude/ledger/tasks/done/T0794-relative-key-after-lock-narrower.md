---
id: T0794
title: Micro Focus - UFI037 (RELATIVE KEY after 9/068) asks only where the item is used, not at the READ
short: 相对键的疑点
state: merged
worktree: ../koopa-rs-t0794-relative-key-doubt
branch: t0794-relative-key-doubt
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 100
depends: [T0672]
claims: [record_locks.rs, unspecified marks]
commits: [e5d7ccb55]
---

## Brief

By default a READ NEXT loop over a relative file with a RELATIVE KEY stops at a locked record, although most such loops never look at the key then. Mark the item as doubtful and refuse where it is read, as `mark_accepted` does, until something sets it. Tests for both; guide in three languages.

## Time

- 2026-12-29 00:49 → 01:25 runtime-engineer (design only, beside T0859)
- 2026-12-29 02:38 → 02:52 runtime-engineer (code and tests, nothing built)
- 2026-12-29 03:45 → 06:47 runtime-engineer (beside T0859 until 04:40; 127 min from there)
- 2026-12-29 → 07:11 runtime-engineer (review 1; nothing built)

## Log

- 2026-12-27 03:47 pm: created from the second review of T0672.

- 2026-12-29 02:40 runtime-engineer: design in Notes, case table in the worktree; no code; goes on after T0859.

- 2026-12-29 02:52 runtime-engineer: code, tests, docs and case table written in the worktree, uncommitted. Nothing compiled or run: waits for a machine, after T0859.
- 2026-12-29 12:48 PM: closed, in main with e5d7ccb55.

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

## Review 1 (RETURN)

T0794 review of b84877ecd (base f7cdd7a45): **RETURN**

There are three ways the doubtful key is used without a refusal, so the program goes on silently. Paths are relative to /home/demo/Workspaces/koopa-rs-t0794-relative-key-doubt. Nothing was built and the branch was not run. All findings are by reading, except where a run on the older main binary is named.

Must fix

1. **The doubt carried by a group MOVE is not seen by file statements.**
   - Place: `crates/cobaltite-ir/src/undefined.rs`, `number_uses`. It keeps only places that pass `is_number`, which are the keys in `followed_numbers`. `uses()` gives nothing for READ, WRITE, START, REWRITE or DELETE.
   - Input: 9/068, `MOVE KEYS TO COPIED` (carries the mark to CN), then one of:
     - `WRITE HR AFTER ADVANCING CN LINES`
     - CN as DEPENDING ON, LINAGE or ASSIGN
     - `READ H` or `START H`, where CN is the RELATIVE KEY of a file H that is not followed, or lies in the RECORD KEY of an indexed H
   - Result: the statement runs with the doubtful number, with no UFI037. All three ways share this function.
   - RKL-005 promises that the copy is refused. Its test tries only DISPLAY.
   - `is_watched` instead of `is_number` looks like the right filter. Check that it does not refuse a READ only because its record area is marked.

2. **STICKY-LINKAGE"2" keeps a link to the key.**
   - Place: `follows_number` (same file) looks only at `addresses_linkage`. That is computed at `crates/cobaltite-ir/src/lower.rs:838` from ADDRESS OF items only, not from `keeps_all_links`.
   - Input: `CALL 'U' USING GN` before the lock, READ G NEXT gives 9/068, then `CALL 'U'` without USING, where U does `DISPLAY P`.
   - Result: U shows the doubtful number. The second CALL has no argument to check, and U has no watched items.
   - A run on the main binary confirms that the second CALL reads the caller's current value (0003, then 0005 after a MOVE). That the mark is missed is by reading.
   - Fix: treat `keeps_all_links()` of any program in the run like `addresses_linkage`.
   - Same family, please check: T calls U USING GN, U calls T again (LOCAL-STORAGE recursion), the inner T gets 9/068 and returns, and U uses P.

3. **CALL ... RETURNING/GIVING GN that fails takes the doubt away.**
   - Place: `call_forgotten` includes the RETURNING item. The mark is cleared before the call by `forget_called` in `crates/cobaltite-interp/src/lib.rs:1542`, by `before_end` in `crates/cobaltite-llvm/src/emit/undefined.rs`, and by `Cobol.defines` in Java.
   - Input: 9/068, `CALL 'NOPE' RETURNING GN ON EXCEPTION DISPLAY GN`.
   - Result: the old number is shown without UFI037. The run on main shows that GN keeps its old value in this case.
   - The mark may go only when the value is put there.

4. **RKL-020 to RKL-022 have no test. This is a must, not acceptable.**
   - They are refusals. `docs/dialects/compatibility/execution.md` also states the RKL-020 list in three languages (LINKAGE, table, XML, JSON, EXEC CICS, EXEC DLI, INVOKE, SEND, RECEIVE, USE FOR DEBUGGING). testing.md requires a test at the place of each refusal and for each claim in the docs.
   - Each needs the default and `unguaranteed`. Most are one more line in `relative_key.rs`: key in LINKAGE, key in a table, STRING INTO, STOP GN, ASSIGN.
   - A form that another refusal stops first is not a case: take it out of the row and the docs, with the reason.

5. **The guide has no example.**
   - `docs/using/input/README.md:1050` (and zh, ja) says in one table cell that the READ and the statements up to the use are done, also what they wrote. That text is right and equal in the three languages.
   - task-work asks for an example to copy, run by a test, when existing programs behave differently. Missing: a short READ NEXT loop that writes before it uses the key, what is already written when it stops, and the corrected form.

Minor

6. **UNSTRING ... INTO GN is refused as a use.** `unknown::places` counts the INTO items, and `forgetting_uses` checks them. The docs say the refusal is only for a use "before something is put into it". There is no row for it. Either let a whole INTO item end the doubt, or add the row and name it in the docs beside STRING.

7. **RKL-010 (SQL host variable) says `read` for compiled.** The native path is separate code (`check_read` in `crates/cobaltite-native/src/sql.rs:92`) and has no test for this mark.

8. **Doubt: CLOSE with 30 may say "lost" too early.** Place: the `is_replaced` branch in `crates/cobaltite-runtime/src/keyed.rs` and its twin in `KeyedFile.java`. It does not ask whether another run is still a user of the old, deleted side file.
   - Order: A and B share the file, A changes a record and keeps only its readers' SELECT, the side file is deleted, C makes a new one, A closes (30, "lost"), and then B closes as last user of the old side file.
   - By reading, B still saves A's change into the data file, over what C has. FBR-101 has no run B. Add the row and see what happens.

Checked, nothing found

- **Uses that are seen or excluded:** REDEFINES and RENAMES (by address), reference modification, subscripts, DISPLAY of the group, CALL BY REFERENCE, CONTENT and VALUE, an item before the key in its record, GLOBAL, EXTERNAL, LOCAL-STORAGE, address taken. A program with USE FOR DEBUGGING is excluded as a whole (its test is point 4).
- **What ends the doubt:** MOVE, COMPUTE, INITIALIZE, ACCEPT, a successful READ NEXT, a sequential WRITE, CANCEL. INITIAL programs go through the same `unload`.
- **Three ways:** same message text; what was displayed before the refusal is compared in run, compiled and Java.
- **UFI037:** tested at the use and at the READ, at the default and at `unguaranteed`, also between two runs and between processes.
- **Side file:** the CLOSE checks are made with the gate held. FBR-102 covers a last user killed before the removal, in each way and mixed.
- No vendor comparison, no task ids in the docs, trailers present.

"Affected" in the task file has to be written again after 1 to 3.

Lines for cases.md

- Common: a mark that a MOVE carries to a copy: use the copy in every kind of statement which checks the original (files, ADVANCING, DEPENDING ON, key of another file), not only in DISPLAY.
- Common: "a program called can keep the address": also by a directive (STICKY-LINKAGE"2") and by a program which is called again before it came back, not only by ADDRESS OF.
- Common: a receiving item of a statement that fails (CALL RETURNING with ON EXCEPTION, SIZE ERROR, end of input) keeps its old value, and so its mark.
- Files and locks: a "changes are lost" message: does another run which still holds the old file save them later?

## Review 1, worked in (2026-12-29 07:11): uncommitted, never compiled

- 1: a MOVE of the group is the use (`carries`); the mark stays with the item. RKL-005.
- 2: `keeps_addresses` (LINKAGE address or STICKY-LINKAGE"2"), and `is_recursive` of the program itself: refused at the READ. RKL-024, 025.
- 3: the mark goes where a value is put: RETURNING, ON SIZE ERROR (`keeps_value`), REMAINDER, UNSTRING. RKL-026 to 030.
- 4: RKL-020 to 023 have cases, default and unguaranteed. Taken out, as another refusal comes first: a key in a table (RELATIVE KEY has no subscript), STOP with an item ("not supported: STOP GN"), SEND and RECEIVE (Micro Focus has no communication module). STRING INTO a numeric key is UDT043; the case has the key described as characters.
- 5: a second example in the guide (en, zh, ja), tested by cases.rs `the_example_of_the_guide_with_a_relative_key...`. RKL-031.
- 6: UNSTRING into the whole item ends the doubt. RKL-029.
- 7: SQL host variables in a compiled program: compile.rs. RKL-010.
- 8: the reviewer was right by reading: the last user of the removed side file wrote the lost changes over those of the third run. Now it does not (`is_of_others`, Java `isOfOthers`), and gives 30. So does one whose third run has ended, by the state of the data file. FBR-103, 104; the message is now "which had them, and the file was opened or changed without them since".
- The results at unguaranteed were seen with the program built before (run only); nothing else was run.
- Affected: against main no program that ran to its end stops now. One that stopped at the READ goes on to the first use of the key, so what is between is done, also what it writes. With a side file deleted from outside, a CLOSE that wrote old changes over those of another run gives 30 and a warning. docs/using/input/README.md, "A file which one run opens twice" (en, zh, ja).
- With a machine: check; interp mf_record_locks, sql; java mf_record_locks; runtime; cli compile relative_key, two_runs, two_runs_sequences; rules; precheck f7cdd7a45. About 30 min.

## Joined on batch293 (runtime-engineer, 2026-12-29 09:00; not compiled)

- Step `01-t0794.patch` in `~/.cobaltite/patches/batch294/join-files/`, all steps uncommitted in `../koopa-rs-join-files-294`; tests in `commands.txt` there.
- Conflicts: `areas.rs` of Java (both kept), `lib.rs` of native (first the doubt of the key, then the policy of batch293). Metadata `VERSION` 40.

## Compiled and tested in the joined tree (runtime-engineer, 2026-12-29 09:04 to 10:45)

- Commit e5d7ccb55 on `join-files-294` (`../koopa-rs-join-files-294`), base 6392beb6e; corrections of tests in cfb8702f1, the tip.
- USE FOR DEBUGGING: Java leaves it out, so its READ is not refused there; case of its own (RKL-032, RKL-033) and a line in `three_ways/differences.tsv`.
- Tests: the tip of `join-files-294`, counts in the report to the PM.
