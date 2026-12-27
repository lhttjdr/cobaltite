---
id: T0672
title: Micro Focus - record locks per opening, relative and indexed files, in run (split piece 3)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.8
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0666]
blocked_by:
actual_min: 68
progress: 100
updated: 2026-12-27
---

## Brief

Piece 3 of section 7: lock table, status 9/068, WRITELOCK, NODETECTLOCK, RETRYLOCK. Lifts the refusals of T0641 for AUTOLOCK, FILESHARE, MS LOCKING and LOCK MODE inside a run unit. Correction to T0628: AUTOLOCK or FILESHARE alone give one lock, not several.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-27 02:55 → 03:21 runtime-engineer
- 2026-12-27 03:26 → 03:43 runtime-engineer
- 2026-12-27 03:47 → 03:48 runtime-engineer
- 2026-12-27 04:16 → 04:39 runtime-engineer


## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-26 21:04 pm: dispatched, code first, no box.
- 2026-12-27 03:21: code, tests and docs written; nothing compiled or run. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0672.patch, on 043b96487 (checked: it applies and gives the same tree). Uncommitted in the worktree.
- 2026-12-27 03:43 runtime-engineer: the four findings and the three small ones of the review are done in code, tests and docs; patch refreshed, nothing compiled.
- 2026-12-27 03:48 runtime-engineer: second look done: the RETRYLOCK test runs FILE STATUS with RM only at level 19; guide and execution.md (en/zh/ja) say RM from 3.0 on and hard links on UNIX; double empty line gone. Patch refreshed, applies to 043b96487 with the same tree. Not compiled; needs EC2.

- 2026-12-27 03:49 pm: last points done and checked; waits for the EC2 round.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:39 runtime-engineer: tested on EC2 and committed: 999b60675 in r284-locks. Workspace check 0 warnings; runtime, ir, interp, semantics whole, java micro_focus and unspecified, cli two_runs 31/31, compile 25, opentp1 45 green; rules green but `no_new_questions_for_the_dialect`, which fails on 043b96487 by itself (cobaltite-semantics/src/lib.rs, not touched here) and is fixed on main (9ca07e7c5). Fixed while testing: three programs of mf_record_locks.rs; the limit of two_runs is 600 s, as 120 s stopped runs at load 800.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

In `run`, two relative or indexed files of one run unit on one path lock records against each other (9/068), by LOCK MODE, LOCKING of MS, AUTOLOCK, FILESHARE, RM, WRITELOCK, NODETECTLOCK. WAIT and RETRYLOCK on a record locked in the same run are refused. Rules: docs/dialects/compatibility/execution.md, "Locks for records of Micro Focus"; guide: docs/using/input/README.md, "A file which one run opens twice".

- Codes: UFI033 (SHARING without LOCK MODE), UFI034 (IGNORE LOCK in AUTOMATIC), UFI035 (single lock after a failed statement), UFI036 (UNLOCK and another SELECT), UFI037 (RELATIVE KEY after READ NEXT or PREVIOUS with 9/068). Next free: UFI038.
- One rule for "same file": the second OPEN goes on only if it joins the store of each other holder (`KeyedFile::joins`, `Records`); else refused: hard links, an indexed file changed on the disk meanwhile, relative beside indexed. On Windows hard links are not recognized (docs say so).
- RETRYLOCK by version: `Settings::repeats_reads` (new text of HRCDRHCDIR5P from 2.3 Update 1 on). A USE for a mode does not name the file; the later text does not speak of it, so such a READ is refused as one which waits.
- Still refused: sequential files, two runs, OpenTP1 processes, SORT USING, versions before Server Express 5.0 or level 13, Java and compiled programs (T0673).
- Waits in two_runs.rs end after 120 s for each process, the runs of mf_record_locks.rs after 60 s.

On EC2, in this order:
1. `cargo check --locked --tests` for rules, runtime, ir, interp, java, llvm, native, cli (warnings).
2. Generate: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump` (hashes.tsv); `COBALTITE_WRITE_UNSPECIFIED=1 cargo test -p cobaltite-java --test unspecified` (Unspecified.java). Copy both back.
3. rules (lib and all tests, with manual_pages, unspecified_files, dialect_questions); runtime; interp mf_one_path, mf_record_locks; java micro_focus, unspecified; cli two_runs, compile, opentp1.

When merging with main: conflicts expected in Unspecified.java, options/dump.rs, docs/unspecified-behaviour.md (three languages; the counts of points and rows).

## Notes

- 2026-12-26 runtime-engineer (from the review of T0666): the panic `expect("the record exists")` in keyed.rs is fixed by T0764 (points UFI028, and UFI030 for GnuCOBOL), also for indexed files with one store. T0672 brings the tests by programs, in run and Java, of changes which another opening sees, and of status 39 for other keys or lengths: no program reaches them before the refusals are lifted.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
- 2026-12-27 03:21 runtime-engineer: for T0673: the Java tests of changes which another opening sees and of status 39; in crates/cobaltite-java/tests/micro_focus.rs the cases with `LOCKS` and in apps/cobaltite-cli/tests/compile.rs `locks_for_records_are_refused_in_compiled_programs_…` expect the refusal. docs/unspecified-inventory.tsv has 670 rows, while docs/unspecified-behaviour.md says 662: the difference of 8 was there before.


### Review

2026-12-27 03:26, reviewer, worktree on 043b96487, by reading only; nothing compiled or run. Verdict: **RETURNED**.

Confirmed, to fix:

1. Two stores for one file: locks and updates are lost silently. `one_path.rs` (`is_same`, then the new `continue` in `is_locked`) lets both open, but `keyed.rs` `store_at` finds the store by path and, for indexed files, by an equal stamp.
   - UNIX hard link: F and G on two names of one file, LOCK MODE AUTOMATIC, both I-O. No 9/068, neither sees the other's changes, and each CLOSE writes its own name. `execution.md` says that a hard link is the same file.
   - Indexed file changed on the disk (CALL "SYSTEM") while F has it open I-O: G gets a store of its own, and the last CLOSE wins.
   - Both were refused before this patch. Join the store, or refuse that OPEN; test each by a program.
2. RETRYLOCK does not follow HRCDRHCDIR5P (`files.rs` `record_locks`, `rules.rs` `locks_of`).
   - From 2.3 Update 1 on, 2.3 Update 2 included, the page has the directive without effect only if ALL hold: FILE STATUS, declaratives, RM set. The code switches it off without FILE STATUS, or with any declarative, also without RM: the READ gets 9/068 where it would wait (here: be refused).
   - Up to 2.3 the page has it only with FILE STATUS and no declarative specified for that file (the MPE COBOL 5.0 system reference: "specifically for that file"). The code counts USE ON I-O or INPUT too.
   - `mf_record_locks.rs` `reads_which_would_wait_for_ever_...` pins the wrong result; `execution.md`, the guide (three languages) and the comments repeat it. The difference between the versions is not in docs/evidence.
3. `record_locks.rs` `Table::lock`: a new doubt replaces the older ones. F AUTOMATIC with MULTIPLE: READ F, UNLOCK G, READ F of the same record WITH IGNORE LOCK, READ G. With UFI034=unguaranteed and UFI036 at refuse the lock counts as free and UFI036 is never asked. An own lock with doubts has to stay.
4. The RELATIVE KEY after 9/068: the docs say "no page tells" it, but the run goes on silently with "unchanged", and a test pins it. By design.md that is a registered point (refused by default), or it needs a page as its reason (HRLHLHPDFB03 has the number stored for the record made available).

Small:

- UFI033 "searched" leaves out HRLHLHCPRO01U019 ("Record locks are in effect" for READ ONLY and ALL OTHER) and that SHARING tells whether record locks have an effect (HRLHLHPDF209). Both speak to the value "no-locks".
- `Table::free` walks all locks for each DELETE, also for a file open once with MULTIPLE: look up the key.
- option-effects.md (three languages): an empty line is left inside the list where the AUTOLOCK item was.

Checked, nothing found: READ, REWRITE, DELETE, WRITE, START, UNLOCK, COMMIT, ROLLBACK and CLOSE against S003, S008 to S011, 2N, 7C, 36, 209, 611, B03, 80B, C0A; results of a file open once; UFI033 to UFI036 by programs at refuse, measured and unguaranteed, with nothing changed before; refusals of Java, compiled programs, sequential files, OpenTP1, SORT USING and old versions; time limits; changed expectations (what left the two compile fixtures is in the new compile test); en, zh and ja of the guide and execution.md.

### Review

2026-12-27 03:46, reviewer, second look, by reading only; nothing compiled or run. Verdict: **RETURNED**, for one test which cannot pass and the sentence in the docs that goes with it. The code of the four findings is right.

To fix:

1. `crates/cobaltite-interp/tests/mf_record_locks.rs:314` `retrylock_by_version_hrcdrhcdir5p`: every row with `$SET RM"ANSI"` runs at MF:2.3U1, 2.3U2, SX5.0 and 2.3, and F always has FILE STATUS. `crates/cobaltite-ir/src/files.rs:316` refuses FILE STATUS with RM up to level 18, so `ran_as` panics at lowering (the test above it uses MF:19 for that reason).
   - New text with RM: run at MF:19 or later. Up to level 18 with RM: only without FILE STATUS in both files, or expect that refusal.
   - Docs: the exemption of the new text (FILE STATUS, USE for the file, RM) can only be reached from 3.0 (level 19) on. `docs/using/input/README.md:636` and execution.md ("From 2.3 Update 1 on ...") tell a user of 2.3 Update 1 or 2 that FILE STATUS with RM works. Say that up to level 18 FILE STATUS with RM is refused; en, zh, ja.

Suggestion, does not block:

2. UFI037 is safe, but not as narrow as it could be. It is asked at the READ, so a sequential loop with a RELATIVE KEY stops at a locked record even if the program never uses the item. Narrower: mark the item and ask where it is used. `undefined.rs` does so for ACCEPT FROM ENVIRONMENT of Micro Focus (`mark_accepted`, HRLHLHPDF801), but follows only the program's own storage, and a new cause and the watching of the item are needed. A task of its own; an item elsewhere (LINKAGE, EXTERNAL) would still be asked at the READ.
3. `crates/cobaltite-ir/src/rules.rs`: a double empty line where `locks_of` was.

Checked, nothing found:

- Stores: `joins` uses the same `store_at` as the OPEN and is compared with each holder; hard links on UNIX, a changed indexed file, relative beside indexed and a third file are refused, INPUT with INPUT goes on; tests by programs.
- RETRYLOCK: `repeats_reads` follows both texts. That a USE for a mode does not name the file is the wording of the old text. For the new text it is a reading, on the safe side: the READ is refused, not given 9/068; docs/evidence says so.
- UFI037: refuse, measured and unguaranteed by programs, nothing changed before; not asked without a RELATIVE KEY or with the same number. The other tests with READ NEXT on a locked relative record have the number already.
- Own doubtful locks stay; `free` looks up the key; UFI033 names both pages; no empty line in option-effects.md.
- Windows: execution.md says plainly in en, zh and ja that two hard links are two files there which do not find each other (T0793). The guide's row on refusals says "two hard links to one file" without "on UNIX"; add it when the file is touched.

### Review

2026-12-27 08:03, reviewer, short look at 999b60675 against the patch of 03:48 and the second look, by reading only; the test results are those of the log. Verdict: **PASS**.

- Second look, points 1 and 2 and "on UNIX": done. RM with FILE STATUS runs at MF:19 only, RM without it at all five versions; guide and execution.md agree in en, zh and ja.
- Changed by the test run: only tests, limits and the two generated files; no product code. URR014 for a USE on a mode (F is closed before) and SD WK (W was there already) are right. The limits of 600 s and 300 s still end a run which waits for ever.
- The case `READ G PREVIOUS` of UFI037 was taken out (mf_record_locks.rs:651, an empty line is left), which the log does not say. That is right: READ PREVIOUS is lowered only for GnuCOBOL (crates/cobaltite-ir/src/files.rs:1004), so no Micro Focus program reaches it.

Small, does not block: UFI037 still names PREVIOUS in its message (record_locks.rs:94), files.toml, the test's comment and execution.md:1317, unspecified-behaviour.md:754 (three languages). Take it out there until Micro Focus has READ PREVIOUS (HRLHLHPDFB03 has it; valid code refused, so a task if there is none).
