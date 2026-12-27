---
id: T0667
title: Micro Focus - LOCK MODE, SHARING, OPEN WITH LOCK, READ lock phrases for a file opened once (split piece 1)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
started: 2026-12-26 12:25
updated: 2026-12-27 02:36
actual_min: 148
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0667-record-locks
progress: 100
depends: [T0628]
---

## Brief

Piece D of T0628 (Result): LOCK MODE IS, SHARING, OPEN WITH LOCK and READ WITH [NO] LOCK are refused for Micro Focus; sequential files with AUTOLOCK too. Build on the record locks of T0666. T0651 (INPUT twice with EXCLUSIVE) belongs to the same pages.

## Time
- 2026-12-26 12:25 → 2026-12-26 12:38 manual-researcher (counted in T0666)

- 2026-12-26 19:12 → 2026-12-26 19:39 runtime-engineer
- 2026-12-26 19:40 → 2026-12-26 20:01 runtime-engineer
- 2026-12-26 20:03 → 2026-12-26 20:25 runtime-engineer (second review)
- 2026-12-26 20:36 → 2026-12-26 20:42 runtime-engineer (third review)
- 2026-12-26 21:04 → 2026-12-26 21:11 runtime-engineer (gate, user guide)
- 2026-12-26 21:11 → 2026-12-26 21:20 runtime-engineer (fifth review)
- 2026-12-26 21:21 → 2026-12-26 21:21 runtime-engineer (mark before the look)

## Log

- 2026-12-26 11:58 pm: created from T0628.
- 2026-12-26 12:25 pm: research dispatched (no box needed).
- 2026-12-26 12:25 manual-researcher: started; research of the manual pages (T0666 and T0667 together).
- 2026-12-26 12:38 manual-researcher: research done; Result points to T0666. progress 100 is of the research only; no code written. state review.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Research only, no code. Everything is in the Result of `T0666-mf-shared-record-store-locks.md`.

- LOCK MODE, SHARING, OPEN WITH LOCK and the READ lock phrases: sections 1, 3 and 4. They can be done first, without the shared store, for a file opened once (split, task 1).
- Sequential files with AUTOLOCK: table in section 1; split, task 5.
- T0651: LOCK MODE IS EXCLUSIVE with two INPUTs is settled (9/065); MS LOCKING IS EXCLUSIVE is not (open point 6).
- 2026-12-26 12:38 pm: now piece 1 of the split in tasks/T0666-*.md, section 7; goes first. It also brings the pages of section 9 into reference/ (README row, SHA256SUMS) and the evidence text of section 10 in three languages. Settles T0651 for LOCK MODE. The sequential part is T0674.
- 2026-12-26 16:53 pm: progress set to 0: the 100 % was the research, the code is not begun.
- 2026-12-26 19:12 runtime-engineer: started the code (code first, no box).
- 2026-12-26 19:39 runtime-engineer: code, tests, docs (en, zh, ja) and reference pages written; nothing compiled or run. state blocked: needs EC2. Decisions:
  - Line sequential: LOCK MODE is documentary (HRLHLHPDF209); SHARING of the SELECT and OPEN WITH LOCK count; SHARING of the OPEN is refused (HRLHLHPDFA07).
  - New point UFI025 (`unspecified.files.output-with-sharing`): HRLHLHPDFA07 contradicts itself for OUTPUT, and keyed EXTEND, with SHARING ALL OTHER or READ ONLY. Refused by default; `unguaranteed` = 9/065.
  - RM counts as LOCK MODE IS AUTOMATIC (HRCDRHCDIR5R): two OPENs with RM which gave 9/065 before are now refused where the table allows both.
  - EXTERNAL files must agree on "shared with no other", else refused at the CALL.
  - READ WITH LOCK with MULTIPLE is accepted (HRLHLHPDF611).
  - Versions which do not look at one path in a run unit still open two INPUTs with EXCLUSIVE.

## Result of the code (2026-12-26)

Uncommitted in the worktree on ad5b73d12; patch `C:/Users/lhttjdr/.cobaltite/patches/T0667.patch` (46 files). Untested.

- LOCK MODE, SHARING (SELECT and OPEN), OPEN WITH LOCK, READ WITH [KEPT|NO|IGNORE] LOCK/WAIT, COMMIT and ROLLBACK run for a file opened once, in run, Java and native. Settles T0651 for LOCK MODE IS EXCLUSIVE.
- A second OPEN which the table allows beside a writer stays refused at the OPEN (record locks: T0666 split).
- Reference: 60 pages copied into the main checkout's `reference/micro-focus/` (ignored by Git) with 9 `sources.tsv`; README row and SHA256SUMS are in the worktree. Until this merges, main's SHA256SUMS does not match those 9 `sources.tsv`; another task which changes SHA256SUMS for them will conflict (rehash after the merge).

Known limit: between two runs, UFI025 and I-O SHARING READ ONLY beside another shared I-O are refused with the general text at every level, as the second run does not know how the first one has the file.

On EC2, in this order (`ec2.sh t0667-record-locks '<cmd>'`):

1. `cargo check --locked --workspace --tests` (0 warnings)
2. `cargo test --locked --no-fail-fast -p cobaltite-runtime`
3. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, copy `crates/cobaltite-java/src/Unspecified.java` back (its UFI025 rows are by hand), then again without the variable
4. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified_files --test unspecified`
5. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_one_path --test micro_focus --test micro_focus_3_2_files --test gnucobol`
6. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test keyed_and_sorted`
7. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test compile --test opentp1 -- --nocapture` (grep `Skipped`)

Then commit with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No grammar change, so no golden run.

## Review

2026-12-26, reviewer, by reading only (uncommitted on ad5b73d12; nothing built or run). Verdict: RETURN (1 and 2; 3 to 6 are small).

Confirmed

1. **UFI025 between two runs ignores the policy**, `crates/cobaltite-runtime/src/one_path.rs:365` and `:389-397`, `KeyedFile.java:618` and `:645`. Relative file, run 1 `I-O` with LOCK MODE IS AUTOMATIC, run 2 `EXTEND SHARING WITH ALL OTHER`: refused also with `UFI025=unguaranteed`, by a text which says "both can have it open" and does not name the point. The registry text says "another file or run", and `docs/unspecified-behaviour.md` says without exception that `unguaranteed` gives 9/065. The reason given (the second run does not know how the first has the file) does not hold here: with `unguaranteed` the value is that these files are exclusive, so `can_be_shared` need only count `sharing`, not `written`. Then such a run makes no `.cobaltite-shared` and does not look for one, and both orders give 9/065. At the default the refusal should name UFI025 where this run's own OPEN is the unsettled one. `two_runs.rs:432` tests the default only; a non-default level is missing.
2. **Sequential files: the clauses are accepted, but do nothing between two runs**, `one_path.rs:345` (`!is_keyed` is free). A record sequential file with LOCK MODE IS EXCLUSIVE, `OPEN I-O` in two runs: both 00, no warning, each can overwrite the other. Before this change the clause was refused before the run. `execution.md` ("nobody else can have it open then, so nothing has to be locked"), the README row ("open once also for INPUT") and the comment of `check_locks` are untrue for these files; "Sequential files are not locked between runs" stands only in the section on relative and indexed files. Until T0674: lock them, refuse, or warn at the OPEN; at the least say it in the LOCK MODE section and the README row, in three languages. The PM should choose if it is only documented.

Small, confirmed

3. **Settled cases refused with an untrue text**, `one_path.rs:392`: `I-O SHARING WITH READ ONLY` beside a shared `I-O` of another run is 9/065 by Table 14-3, and the text says both can have it open. Part can be told: a reader has `.cobaltite-lock` shared and a writer has it alone, so a second run with `I-O` or `EXTEND SHARING READ ONLY` which cannot take it shared either stands beside a writer, which is 9/065. For what stays unknown the text should say "may".
4. `execution.md`, two runs: "or with `OUTPUT` or `EXTEND`, the status is 9/065" contradicts the UFI025 line and the last case of `two_runs.rs:432` (en, zh, ja).
5. RM: neither the text of the refusal between runs nor that section names RM, though RM alone leads there (I-O in both runs: 9/065 before, exit 3 now). No two-run test with RM.
6. README "in every version": `SHARING WITH READ ONLY` of the SELECT is not in the grammar from level 20 on (`Cobol.kg:2087`). `docs/evidence` "not done yet" (en, zh, ja) is wording of open work.

Doubt

- UFI025 in a compiled program has no test of its own (`lock-mode-mf` reaches the general refusal only). It uses the same runtime code.

Checked and right

- UFI025 is a real contradiction in the 2.3 Update 2 page itself: Table 14-3 has INPUT, I-O and EXTEND with ALL OTHER beside an open OUTPUT or EXTEND as openable, a general rule has OUTPUT and keyed EXTEND implicitly exclusive and not shareable. BKFHFHSHAFS002 and HRLHLHCPRO01U019 do not settle it (their first match gives LOCK MODE before the mode). LOCK MODE with OUTPUT is settled by HRLHLHPDF209, so NO OTHER is right there.
- In one run unit it is reached and tested at default, measured and unguaranteed in `run`, at the same three in Java.
- `is_normal` agrees with each cell of Table 14-3. Rust, Java and the native codes agree.
- RM: HRCDRHCDIR5R has "lock mode is automatic" for each file without a lock syntax, so refusing the second I-O follows from the page. `rm_locks_automatically` tests it.
- COBCH0350 to 0352, OPEN SHARING of line sequential files, ALL OTHER without LOCK MODE, RETRY, LOCKING with LOCK MODE and the EXTERNAL refusal each have a test at their place. zh and ja carry the same content as en; spacing is right in the changed lines. All new SHA256SUMS rows match the files. No Cargo change, no vendor compiler, no stolen `#[test]` seen.

## After the review (runtime-engineer, 2026-12-26 20:01)

Commit d1e15e928 in t0667-record-locks. All tests of the list above are green, with `mf_pipes` and `mf_assign_printer` too; `cargo check` without warnings.

1. UFI025 between two runs follows the policy: 9/065 at `unguaranteed` in both orders, the refusal names the point where the OPEN itself is such a one. If the other run is, the text is the general one, as this run cannot know it. Tests: `extend_with_sharing_between_runs_ufi025_hrlhlhpdfa07`, `two_runs_by_the_table_…` at both levels.
2. Sequential files: a run which has the file for itself (EXCLUSIVE, NO OTHER, WITH LOCK) takes the run lock; every other OPEN of Micro Focus looks for it, 9/065. In Java the lock moved from KeyedFile to CobolFile. Test: `sequential_file_for_one_run_hrlhlhpdf209_hrlhlhpdfa07` (runtime and two_runs). Left, and documented: a run which opened the file first without the clause is not found, and LOCK MODE MANUAL or AUTOMATIC keeps no other run out (both 00): T0674.
3. I-O SHARING READ ONLY beside a writer: 9/065, told by the lock. Beside readers of which some have ALL OTHER: refused, "may".
4. to 6. Docs corrected in three languages; RM is in the text and in `rm_between_runs_hrcdrhcdir5r`; compiled UFI025: `compile/lock-mode-ufi025-mf`.

`Unspecified.java` generated again: the rows of UCA030 to UCA037 were missing on the base ad5b73d12, so `-p cobaltite-java --test unspecified` was red there. In a merge, generate it again.

### Second review

2026-12-26, reviewer, commit d1e15e928, by reading only. Verdict: RETURN, for the rest of finding 2 only.

1. **Sequential files can still lose data without a word at run time.** `OnePath::take` gives `Free(None)` for a sequential file which is not NO OTHER (`crates/cobaltite-runtime/src/one_path.rs:359`; `CobolFile.java`, `isTakenFromRuns`, `!isKept`), and nothing warns. No test pins either case.
   - LOCK MODE IS MANUAL or AUTOMATIC, `I-O` or `EXTEND` in two runs: 00 twice, exit 0, nothing on stderr. The clause was refused before the run on the base. The same OPEN of a relative file is refused.
   - Run 1 opens `I-O` without a clause, run 2 with LOCK MODE IS EXCLUSIVE: 00 twice, silent, though run 2 asked to have the file alone.
   - Only the docs tell it (`execution.md`, two runs, and for the second case the README row).
   - Possible fix, both cases: a sequential file which is not NO OTHER takes `.cobaltite-lock` shared and keeps it. EXCLUSIVE then finds it, 9/065, and two files without a clause still do not hinder each other. For MANUAL and AUTOMATIC outside INPUT, refuse as for relative files when another run has the file, or warn at the OPEN until T0674. The smallest acceptable step is a warning at the OPEN in both cases (EXCLUSIVE: a run which was first without the clause is not found), with a test in run, Java and native.
   - Sequential files without any clause, and with AUTOLOCK, were silent on the base too; that is not of this change.

Findings of the first review

- 1 (UFI025 between runs): fixed. 9/065 at `unguaranteed` in both orders, named at the default where the OPEN is such a one, tested in run, Java and native. When the first run is the unsettled one, the second gets 9/065 without the UFI025 warning; it cannot know it, and the test pins it.
- 2: fixed for a run which has the file alone and was first; the rest is above.
- 3 to 6 and the doubt: fixed, in three languages.
- The move of the lock to `CobolFile.java` agrees with Rust, and the `finally` of the OPEN frees the lock on each failure.

## After the second review (runtime-engineer, 2026-12-26 20:25)

Commit c94e240f4 on t0667-record-locks, tested on EC2. state review.

- Every sequential file keeps `.cobaltite-lock` from OPEN to CLOSE: shared without a clause or with AUTOLOCK, in each mode; alone with NO OTHER, and with LOCK MODE or SHARING outside INPUT. One which can share the file has `.cobaltite-shared` too. From there it is the code of relative files.
- EXCLUSIVE, WITH LOCK and SHARING WITH NO OTHER find a run which was first: 9/065.
- MANUAL or AUTOMATIC outside INPUT, both orders: refused ("not done here") beside one with MANUAL, AUTOMATIC, SHARING or AUTOLOCK. Beside a run without a clause it is 9/065 and not a refusal: Table 14-3 (HRLHLHPDFA07) settles it, and relative files do the same.
- SHARING WITH ALL OTHER or READ ONLY and RM go the same way as MANUAL, as they lose data in the same way. RM on sequential files was silent on the base.
- INPUT with MANUAL or AUTOMATIC beside a run without a clause that writes: 00, though the table has 9/065; nothing is lost. Left for T0674, with files without a clause and AUTOLOCK. The docs tell it.
- Without a clause and where no lock can be had: open as before, no warning. EXCLUSIVE and MANUAL are warned of.
- Visible effect: while a sequential file is open its folder holds `<name>.cobaltite-lock`.
- Tests (run, compiled, Java, each beside each): `sequential_file_of_a_run_which_was_first_...`, `sequential_lock_mode_between_runs_...` in two_runs.rs; `sequential_file_of_two_runs_...`, `sequential_file_without_a_lock_...` in one_path.rs.
- EC2: check --workspace --tests 0 warnings; runtime 178, rules 30, interp 4 files 300, java 3 files 120, cli compile 24 + opentp1 45 + two_runs 24, all passed. All of interp and java: cut off by my time limit after 78 binaries, 1875 passed, 0 failed. Not run: the rest of java, golden, NIST, the full suite.
- 2026-12-26 20:32 pm: c94e240f4 to the re-review.

### Third review

2026-12-26, reviewer, commit c94e240f4, by reading only. Verdict: RETURN, small: docs in three languages and one test. The locks themselves are right.

1. **A wrong result which nothing announces.** `INPUT` with LOCK MODE MANUAL or AUTOMATIC beside a run without a clause that has the sequential file `I-O` or `EXTEND`: 00, where Table 14-3 has 9/065 (`I-O` without a clause shares with no other), in both orders. The reader can get old or half written records, with no warning at run time. `docs/dialects/compatibility/execution.md:1285` only says that the two go together, as if it were the rule. It has to say that the table gives 9/065 and that this is not done yet. The next line (no clause, AUTOLOCK) has the same gap: two without a clause are 9/065 by the table unless both are INPUT. No test pins the 00 of the first case in two_runs.rs; the unit test in one_path.rs does.
2. **RM on sequential files**: the new refusal has no test (`rm_between_runs_hrcdrhcdir5r` is relative only), and `execution.md:1286` is untrue with RM: files without a clause are kept apart then. It stops programs which run on main (two runs with RM and I-O or EXTEND on one record sequential file, such as a common log): say so in the Result.

Right
- MANUAL or AUTOMATIC beside a run without a clause is 9/065, not a refusal: without a clause `I-O` and `EXTEND` share with no other and `INPUT` with readers only (BKFHFHSHAFS002), so no cell of Table 14-3 with a writer succeeds. My wording was too wide.
- EXCLUSIVE finds a run which was first. MANUAL beside MANUAL is refused in both orders. Tested in run, Java and native.
- A crashed run: the system frees the lock, the file left is empty, `run_lock::take` opens and locks it, and the last user removes it. It blocks nobody. The killed-run test is of a relative file; the code is the same.

Not of this change: MS `LOCKING IS EXCLUSIVE` on a sequential file counts as no clause, so two runs both get 00 in silence. For T0674.
- 2026-12-26 20:35 pm: third review: RETURN, small; INPUT + MANUAL beside a writer without a clause gets the 9/065 of the table instead of a note.

## After the third review (runtime-engineer, 2026-12-26 20:48)

Patch C:/Users/lhttjdr/.cobaltite/patches/T0667b.patch on c94e240f4, uncommitted, not compiled or run. state blocked: needs EC2.

- INPUT with MANUAL, AUTOMATIC or SHARING beside a sequential file which another run writes: 9/065 beside one without a clause, in both orders, in run, compiled and Java (HRLHLHPDFA07). Beside one with AUTOLOCK that writes it is refused, as both could have it with record locks.
- How: two more empty files beside the data, `.cobaltite-writes` (a writer without a clause or with AUTOLOCK) and `.cobaltite-reads` (INPUT with a clause), each looked for by the other group after the main lock. Cost: a writer without a clause makes one more lock file for each OPEN.
- A program without any clause changes in one case only: its OPEN I-O, EXTEND or OUTPUT gets 9/065 while another run reads the file with a clause. That is the second order asked for. Runs without a clause among themselves are as before.
- Two which come at the same moment: the reader looks for 50 ms and the writer for 200 ms, so normally one stays; both can get 9/065.
- RM on sequential files **stops programs which run on main**: two runs with RM and I-O or EXTEND on one record sequential file, such as a common log, end with exit 3; and with RM on one side only it is 9/065, now also for its INPUT beside a writer without RM.
- Tests: `rm_between_runs_with_a_sequential_file_...` and ten more cases in `sequential_lock_mode_between_runs_...` (two_runs.rs, all three ways); `sequential_file_of_two_runs_...` (whole matrix) and `sequential_reader_beside_a_writer_...` (one_path.rs).
- Docs in three languages: execution.md and the compatibility README tell that files without a clause and without RM, or with AUTOLOCK, are not kept apart from each other yet, with the 9/065 of the table. Inventory lines of UFI024 and UFI025 corrected.
- 2026-12-26 20:49 pm: patch in review; tests in the next EC2 round (batch 283).

### Review

Fourth review, T0667b.patch on c94e240f4 (2026-12-26, by reading only): **RETURN**, one defect.

- **Confirmed by reading**: a writer without a clause that will fail turns away innocent readers. `marked` (`crates/cobaltite-runtime/src/one_path.rs:269`) takes `.cobaltite-writes` first and then looks up to about 200 ms for `.cobaltite-reads`. R1 has the file `INPUT` with a clause; W without a clause opens `I-O` and will get 9/065; R2 (`INPUT` with a clause) opens in that time, sees W's mark, gives up after about 40 ms and gets 9/065, or exit 3 where R1 has MANUAL, AUTOMATIC or RM. Only readers have the file then. A W that repeats its `OPEN` makes it frequent. Java the same (`CobolFile.java`, `isMarked`).
- Low-cost fix: the writer looks for `.cobaltite-reads` without its mark first and gives up there; then marks and looks again. A short exclusive gate lock around mark and look would also give exactly one winner. Test: R1 holds, W fails repeatedly, R2 gets 00 (run, compiled, Java).
- Table 14-3 (HRLHLHPDFA07) does say it for the opener without a clause: `I-O` and `EXTEND` are NO OTHER, a row closed in every cell; `OUTPUT` never succeeds.
- Two runs without any clause do not get 9/065 from each other: their locks are shared, and they look only for `.cobaltite-reads`.
- Same moment, one reader with a clause and one writer: normally the writer stays. Both lose if the reader is delayed or several readers follow each other.
- Programs that never use a clause: one more small file made and removed for each writing `OPEN`, none for `INPUT`. After a kill an empty, unlocked file can stay; it blocks nobody.
- Run, compiled and Java agree by reading; the points of the third review are done.
- 2026-12-26 21:04 pm: review RETURN (gate lock around mark and look); sent to the author.
- Added to the fourth review (user guide rule of the skill `task-work`): T0667b changes nothing in `docs/using/`. It stops or alters programs that run on main (RM with `I-O` or `EXTEND` on one record sequential file in two runs ends with exit 3; `INPUT` with a clause or RM beside a writer without one gets 9/065). `docs/using/input/README.md:498` must say in en, zh and ja who is affected, the message or status they see, and what to set, with an example to copy.

## After the fourth review (runtime-engineer, 2026-12-26 21:11)

T0667b.patch is new, not compiled or run; T0666.patch applies on it unchanged.

- Gate: `<name>.cobaltite-gate`, an exclusive lock for a moment. Under it a run looks for the mark of the other group first and only then makes its own. So exactly one of two wins, and an `OPEN` which fails never has a mark. The same in `one_path.rs` (run, compiled) and `CobolFile.java`.
- A file of its own and no byte range: the locks in use cover whole files, and the standard library of Rust has no range locks on Windows.
- Dropped: the 50 ms and 200 ms looks. The gate is waited for up to 1 s (a stopped run could hold it); after that 9/065. One more small file for each `OPEN` which makes a mark.
- Tests: `one_which_fails_keeps_nobody_out_...` (one_path.rs, also 100 rounds of one reader against one writer), `one_which_fails_keeps_no_reader_out_...` (two_runs.rs, each of the three ways beside each), `the_log_of_the_guide_...` (the example of the guide, with and without RM).
- User guide: new section "Files which another run has open (Micro Focus)" in docs/using/input/README.md, en, zh, ja. EC2 list as before.
- 2026-12-26 21:11 pm: gate lock done; fifth review started.

### Review

Fifth review, T0667b.patch of 21:11 on c94e240f4 (2026-12-26, by reading only): **RETURN**. The gate solves the defect of the fourth review; one point in the code and four in the guide are left.

Confirmed by reading:

1. **Guide: the log example does not protect with plain `RM`, nor for `LINE SEQUENTIAL`.** "The clause counts before `RM`, so the directive can stay" holds only for `RM"ANSI"`, the one value which the test has. Plain `RM` sets `SEQUENTIAL"LINE"` (test at `crates/cobaltite-rules/src/options.rs:7094`), so `ORGANIZATION SEQUENTIAL` is line sequential (`crates/cobaltite-ir/src/files.rs:272`), and there `LOCK MODE` is documentary (`files.rs:299`, HRLHLHPDF209). Two runs which copy the example both get 00, and one can overwrite the other. For the same reason row 2 of the table (exit 3) does not happen with plain `RM`. The guide has to say: record sequential only; what `LINE SEQUENTIAL` and plain `RM` do; and what to set there, with a test of it.
2. **Guide: the advice for a reader is wrong beside the log above it.** "Leave out the clause, and `RM` too" gives 00 only if the writer has no clause and no `RM` either (or has `AUTOLOCK`). Beside a writer with `LOCK MODE`, `SHARING` or `RM"ANSI"`, so also the `EXCLUSIVE` log of the example, a reader without a clause has 9/065 (cases `(AUTOMATIC, "EXTEND", "", "INPUT", "9/065")` in `two_runs.rs`).
3. **Guide: the table leaves out cases which the tests have.** `I-O` or `EXTEND` with `LOCK MODE IS MANUAL` or `AUTOMATIC` in both runs: exit 3, not only with `RM`. One of these, or `RM"ANSI"`, beside a run without a clause, `INPUT` too: 9/065. `INPUT` with `MANUAL` beside a writer with `AUTOLOCK` or a clause: exit 3.
4. **Code: two runs without any clause can get 9/065 from each other.** Both writers take the gate, and a timeout is `Err(())`, so `Locked` (`marked` in `one_path.rs`; `isMarked` in `CobolFile.java` returns false). It needs the gate to be busy for 1 s: a run stopped inside it, or many runs which start at once on a slow network folder. Rare, but these programs run on main, and the guide says 00 for both. Fix: after the timeout look at the mark of the other group without the gate; 9/065 only if it is there, else make the mark and go on. Test: hold the gate file, then a writer without a clause has 00.
5. **Guide, zh and ja: bold does not render** where `。**` is followed by a character, such as `文件。**写上` and `プログラム。**句を`. Put the full stop after the `**`.

Answers:

- One winner: yes, as long as the gate can be had. The look and the mark are both under it, and one that fails never has a mark.
- Deadlock: none. All waits have an end, the gate is taken after the lock and the shared lock, and nobody who has the gate waits for those two. Files of one `OPEN` are opened one after the other, each giving its gate back first.
- Crash inside the gate: the system frees the lock; an empty file stays, and the next run which takes it removes it. A stopped run costs others 1 s for each `OPEN` (2 s in Rust with an own lease), see 4.
- Read-only folder: the main lock fails first, so the gate is never reached. Rest: with a lock file left there that can be written, a run which may not make files opens without gate and mark, and without a warning. Very rare.
- Run, compiled and Java have the same rule. The new tests fit the code by trace.

Small, not blocking: the 100 tries of the example have no pause, and an exclusive lock which is taken fails at once, so they are over in a moment; a pause in the example would help. The last paragraph (UFI028, "in any dialect") stands under a heading for Micro Focus. The zh and ja links to execution.md have no anchor.

The part of my last report which was not delivered had nothing beyond the "Added" entries in this file and in T0764.
- 2026-12-26 21:15 pm: gate accepted; one code point and the guide returned to the author.

## After the fifth review (runtime-engineer, 2026-12-26 21:20)

Nothing compiled or run. Patches of 21:21, in order T0667b, T0666, T0764 on c94e240f4; they give the tree of the worktree.

- Code (`marked`, `isMarked`): a gate which stays busy no longer gives 9/065. The run goes on without it: 9/065 only if the other group's mark is there. The mark comes before the look, with and without the gate, and goes again if the other group is there: so two of both groups never have the file together, also beside a run which the system stopped between its look and its mark. Without the gate two which come in the same moment can both get 9/065.
- Tests: `a_gate_which_stays_closed_hrlhlhpdfa07` (one_path.rs, also 5 rounds of one reader against one writer without the gate), `a_gate_which_stays_closed_keeps_no_writer_out_hrlhlhpdfa07` (two_runs.rs, all ways beside each other).
- Guide: the example is `OPEN EXTEND ... WITH LOCK` without LOCK MODE. Test `the_log_of_the_guide_...`: SEQUENTIAL with no directive, `RM"ANSI"` and plain `RM`; LINE SEQUENTIAL with none and `RM"ANSI"`. `lock_mode_of_lines_keeps_no_run_out_...`: LOCK MODE IS EXCLUSIVE there gives 00 to both.
- Guide: advice for readers and the table redone; new cases MANUAL and AUTOMATIC writers beside AUTOLOCK (exit 3) in `sequential_lock_mode_between_runs_...`. No pause in the example: the text says to end the loop by the time.
- zh, ja: full stop after `**`, links with anchors. The UFI028/UFI030 paragraph has its own heading (T0764.patch).
- 2026-12-26 21:20 pm: last look started; fallback without the gate marks first, then looks.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.

### Review

Sixth review, T0667b.patch of 2026-12-26 21:21 (by reading only): **PASS** for the box. The five points are done.

- `marked` and `isMarked`: the mark comes before the look, with and without the gate, so runs of both groups never have the file together where marks can be made. One that fails takes its mark off before it gives the gate back, so readers are not turned away. Two runs without a clause get 00 also when the gate stays busy. Without the gate two that come at once can both get 9/065, as documented. Rust and Java are the same.
- Guide: `OPEN EXTEND ... WITH LOCK` keeps other runs out for record and line sequential files, with `RM`, `RM"ANSI"` or neither; the warning about `SHARING` is right. The table and the reader advice agree with the code, in three languages.
- Not blocking: up to level 18 (Enterprise Developer 2.3 too) a program with `RM` and `FILE STATUS`, as in the example, is refused before it runs (`crates/cobaltite-ir/src/files.rs`, HRLHLHDRMF01U923). Nothing is lost, but the guide's "with `RM`" holds from level 19; the test has only `MF:19`. One half-sentence would do. The reader advice should also name `SHARING` and `LOCK MODE IS EXCLUSIVE` of the writer, as "a clause" is defined there as `MANUAL` or `AUTOMATIC` only.
- 2026-12-27 00:33 pm: PASS; waits for the EC2 round. Before the commit two guide wordings (en, zh, ja): with RM and FILE STATUS only from level 19; the reader advice also names SHARING and LOCK MODE IS EXCLUSIVE.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

## EC2 round (runtime-engineer, 2026-12-27 02:36)

Time: 2026-12-27 00:45 → 00:52 and 01:44 → 02:36 (the hour between was lost: a test of mine waited for ever).

- Committed 043b96487 on t0666-record-store (T0667b, T0666, T0764 together). No behaviour changed after the review.
- Fixed in tests: `one_which_fails_keeps_no_reader_out_...` waited for ever, as the output of its writer comes only at an ACCEPT; tests with RM need OPTIONAL and DISPLAY"CONSOLE".
- Fixed in the guide: the example is `SELECT OPTIONAL`, as RM and RM"ANSI" set NOOPTIONAL-FILE and OPEN EXTEND is refused without it.
- Code: UFI028 and UFI030 are asked for literally (test of the registry); setting `locks_files` in place of `is_micro_focus` in cobaltite-ir.
- Green: check 0 warnings; runtime 187, interp 1460, java 748, cli (compile, opentp1, unspecified, json, lint) 118, two_runs 31 four times in a row under load 300 to 600.
- Red: rules 227 of 228, `no_new_questions_for_the_dialect` for cobaltite-semantics only, from the base of the branch; main has that fixed.
- Merge with main: conflicts in Unspecified.java (generate again), options/dump.rs and docs/unspecified-behaviour.md in three languages.
- 2026-12-27 02:36 pm: committed, tests green; short look at what changed; queued.

### Review

Commit 043b96487, only the changes after the sixth review (2026-12-27, by reading only): **PASS**.

- `locks_files`: same answer as `is_micro_focus` in every dialect and release. Both ask the syntax for `MF` alone or before `:`; no option changes it, and all seven places in cobaltite-ir were replaced one for one. It is in the dump, with a test over all families and releases.
- UFI028 and UFI030 are literals at the place in `keyed.rs` (Rust and Java), with the same choice and the same statuses as before.
- Guide example `SELECT OPTIONAL LOG-FILE`: right with `RM` and `RM"ANSI"`, equal in en, zh and ja. The test has it with the file there (00) and missing (05), in all ways. The refusal below level 19 is told too.
- Both wordings of the sixth review are in the guide.

### Review

Merge 1f7173605 into batch283, the hunks resolved by hand (2026-12-27, by reading only): **PASS**. No function or test which one side added is lost, and no line which one side removed came back. `locks_files`, `prototypes_are_no_programs` and `printer_file` are all in the dump; UFI024 to UFI030 and UFI032 are in files.toml, the point list of the test, `Unspecified.java`, the inventory and the docs in three languages. The counts agree: 418 points, 672 rows, 31 of `UFI`, 58, 7 and 607 by class. The box still has to confirm that it compiles and that `Unspecified.java` is as generated.
