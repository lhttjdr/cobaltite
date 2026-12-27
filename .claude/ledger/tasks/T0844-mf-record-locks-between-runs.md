---
id: T0844
title: Micro Focus - locks for records between two runs (processes), for record sequential, relative and indexed files
state: review
priority: high
owner: runtime-engineer
size: L
estimate_h: 3
actual_min: 220
progress: 85
depends: [T0674]
updated: 2026-12-28 03:50
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0844-record-locks
branch: t0844-record-locks
claims: [record locks in the runtimes, two_runs.rs]
commits: [b1fb5d8e9, ca0aadf00]
---

## Brief

AUTOLOCK, LOCK MODE and others with I-O of a file which two runs have open are refused at OPEN ("not yet"). The manuals define them (Table 10-5 of lrpdf6: shared, a lock on one record; second access 9/068). Valid code is refused, so it blocks use where several jobs share a file.
Inside one run the locks exist (tasks/done/T0672-mf-record-locks.md); between runs only the file as a whole (T0674). T0675 (OpenTP1 processes) builds on this one.
Plan first: where the locks live (byte ranges of a file beside the data, on Windows and Linux), what a killed run leaves, run/compile/Java together in one file, speed.
Also here, from the review of T0674 (point 4): a writer with SHARING WITH READ ONLY beside a run which extends with AUTOLOCK or LOCK MODE is refused, the table gives 9/065. And its doubt: on Linux a reader beside a run which extends might see a half-written record at a page boundary; confirm or rule out.

## Time

- 2026-12-27 15:40 → 15:43 runtime-engineer (plan)
- 2026-12-27 17:42 → 17:49 runtime-engineer (code first, pieces A and B)
- 2026-12-27 18:15 → 18:35 runtime-engineer (code first, pieces A and B, tests and docs)
- 2026-12-27 18:42 → 18:49 runtime-engineer (corrections after the review)
- 2026-12-27 18:52 → 18:54 runtime-engineer (corrections after the second look)
- 2026-12-27 20:00 → 20:48 runtime-engineer (EC2 runs)
- 2026-12-28 01:25 → 03:38 runtime-engineer (code first, pieces C to F; blocked: needs EC2)

## Log

- 2026-12-27 15:14 pm: created from the review of T0674.
- 2026-12-27 15:43 runtime-engineer: plan written into Result, no code.
- 2026-12-27 15:44 runtime-engineer: plan accepted by the PM; decisions at the end of Result. Waits for T0674 in main.
- 2026-12-27 18:35: pieces A and B written with tests and docs (en/zh/ja), read twice, not compiled, nothing committed; needs EC2. `C:/Users/lhttjdr/.cobaltite/patches/T0844-A.patch` (base 07a061646, tree b553ae2f), then `T0844-B.patch` (tree c639c9dd, which is the worktree); both checked with git apply.
- EC2 runs: `cargo check --locked --workspace --tests`; `test --locked --no-fail-fast` for -p cobaltite-runtime; -p cobaltite-java (with `--test run_records`, mf_record_locks); -p cobaltite-interp; -p cobaltite-rules (manual_pages, unspecified_*); -p cobaltite-llvm -p cobaltite-native; -p cobaltite-cli --test two_runs --test unit_test --test compile --test json. two_runs, the runtime's run_records and the Java run_records on Windows too (LockFileEx), with programs built on EC2.
- To measure: a READ loop of a shared record sequential file, INPUT and I-O with LOCK MODE, against main (each READ of I-O takes the gate; one of INPUT only while another run has it I-O, in Java always).
- A: `run_records.rs`, `RunRecords` in CobolFile.java, checked against each other by crates/cobaltite-java/tests/run_records.rs. B: record sequential I-O between runs, 9/068, WITH WAIT and RETRYLOCK, UFI033-036 between runs, no part of a record for a reader, the writer SHARING WITH READ ONLY after one which extends has 9/065.
- 2026-12-27 18:49: review points 1 to 5 and the doubts corrected, not compiled, nothing committed; needs EC2. Patches renewed on 07a061646: T0844-A.patch (tree 7e400144), then T0844-B.patch (tree 8fdadc01, the worktree); applied in order they give it. The trees named above are replaced.
- 1: without `-records` the lock on the file stays; I-O of records takes it alone or is refused (as on main); INPUT, EXTEND and I-O of lines go on together. All warn, INPUT too. Test: `without_locks_for_records_the_run_goes_on_and_warns` with a second run, and one_path.rs.
- 2: all gates of the names of a file are taken first, in the order of the bytes of their paths, in Rust and Java. Tests: `two_names_of_a_file_in_two_runs` in two_runs.rs (UNIX) and one_path.rs.
- 3: REWRITE with UFI034 to 036 at the default and at `unguaranteed` (in `unsettled_locks_of_another_run`); `programs_which_differ_and_cannot_be_told`.
- 4: `what_locks_and_frees_records_for_another_run`: COMMIT, ROLLBACK, CANCEL, STOP RUN, ON MULTIPLE RECORDS, WRITELOCK.
- Doubts: the guide tells what a run stopped in a READ or REWRITE does to the others (test `a_run_which_stops_in_the_middle_keeps_others_waiting`). The counter test has one more run which keeps the file open, so that no lock is removed while others come. The other new tests wait for a word which the first run displays after its READ, so that its lock is there.
- Later files: `cobrec` with another number than 1 is never removed or written over, and every OPEN of the file beside it is refused, in every dialect (`a_file_with_changes_of_a_later_version_is_not_opened`, and in both run_records tests). C has to use such a beginning (`cobrec2`) as long as entries are in it.
- EC2 runs as above. To measure too: one more look for a file at each OPEN, in every dialect.
- 2026-12-27 18:54: points 6 to 8 and the pipe corrected, not compiled, nothing committed; needs EC2. Patches renewed on 07a061646: T0844-A.patch (tree e41b5643), then T0844-B.patch (tree 92e787c1, the worktree). They replace those above; the EC2 runs are the same, and the Java `run_records` test has to run on Linux.
- 6: `isOfLaterVersion` reads a joined file by its own channel. Test: the Java run_records.rs looks after join and publish, and Rust still finds the areas and the record. All other opens in CobolFile.java and KeyedFile.java read through: no lock is ever on the data file; each `RunLock.take`, `waitFor`, `isFree` and `join` on a side file comes only if this run does not have it (TAKEN, JOINED); exists, isRegularFile, readAttributes and delete open nothing. No other case found.
- 7: Java looks before the status 05 too and refuses, as Rust. A directory is left out in both (status 37 as before). Test: the OPTIONAL part of `a_file_with_changes_of_a_later_version_is_not_opened`.
- 8: on UNIX Java compares the paths themselves, which OpenJDK does by their raw bytes; on Windows by UTF-8. Test with names which are no UTF-8, Linux: `names_and_pipes`, where also a pipe of that name does not stop the look.
- 2026-12-27 20:48: EC2 and Windows runs green, A = b1fb5d8e9, B = ca0aadf00 (tree 171c5ec1, the one tested). A alone was built and tested too: check without warnings, runtime 201 + 7, Java run_records.
- Linux: check --workspace --tests without warnings; runtime, java (run_records, mf_record_locks 41), rules, interp mf_record_locks 41, two_runs 61 of 61 (run, compiled, Java). Windows: runtime run_records 6 and one_path 17, Java run_records 1, two_runs 49 of 49 (run and Java, 22 minutes one at a time).
- Corrected after the first run: READ WITH IGNORE LOCK is not for sequential files (HRLHLHPDFB03), so UFI034 cannot arise between runs here: its test case, code and claims in the docs are gone; the guide has a row of its own for `another run`; two tests had one folder name; two expected texts; a match arm.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.
- 2026-12-28 03:36 runtime-engineer: pieces C, D, E and F written, tests and docs (en/zh/ja), read through twice, not compiled, nothing committed; needs EC2. One patch on main cee675998: `C:/Users/lhttjdr/.cobaltite/patches/T0844-CF.patch` (18 files, 3257 insertions; applies on main 2a070ef6a too, where its changes are ledger only), reverse-checked on the worktree tree. No rules files changed, so no hashes.tsv rows.
  - C/D: `run_records.rs` and `RunRecords` in `CobolFile.java` have header `cobrec2\n` (change count stays at 8, description, states a and b of the data file, FNV-1a sums), entries (write/rewrite/delete; number, length, bytes, checksum), reading with a half entry at the end cut off, `side_state` for every OPEN; `keyed.rs`/`KeyedFile.java` keep a Ledger (shared, or Own for a lone run with a killed run's entries), apply entries on each IO under the gate, append each change, publish record locks by relative number or indexed place, waiting with WITH WAIT/RETRYLOCK, CLOSE of the last writer writes state b then the data file and removes the side file, a reader leaves entries, OUTPUT discards this version's side file, description mismatch refused at OPEN. Keyed input/compile/Java use the same bytes and arithmetic (FNV, big endian).
  - E: keyed shared opens join RunRecords; third mark `.cobaltite-for-readers` for a writer sharing only with readers; shared lock for writers shared with all and readers shared with all; UFI025 decided at the tail (default refused, unguaranteed 9/065); UFI033/UFI035/UFI036/UFI037/UFI028 asked between runs; refusals lifted for relative/indexed shared with AUTOLOCK/FILESHARE/MS/RM/LOCK MODE; new tests in two_runs.rs: mixed pairs for locks and waiting (HRLHLHPDFB03, BKFHFHSHAFS010/012, HRLHLHPDFB07), kill + half entry (Cobrec2), full disk at CLOSE, differing description, GnuCOBOL pending refusal + corrupt data, UFI033/035/037, UFI028, UFI036. Existing tests updated: shared_between_runs_open_together, lock_mode_and_sharing (UFI033 case), extend_with_sharing (both UFI025), rm_between_runs, sequential_lock_mode case, a_file_of_two_closed, unknown_sharing, guide message test. Java run_records test later-version bytes cobrec3. one_path unit test two_runs_by_the_table rewritten for sharing.
  - F: docs/using/input/README.md, docs/dialects/compatibility/execution.md and README.md, en/zh/ja. New side file name and new texts documented; guide quotes the description refusal message tested.
  - "Before reporting": every new refusal has a test at its place: later version (existing test), malformed cobrec2, data fits neither state, pending entries for a dialect that cannot apply, different description/keys/length; UFI033/35/36/37/28 default and unguaranteed; no program of main is stopped (a valid cobrec2 side file exists only from this version; malformed cobrec2 test uses old bytes that were never produced).
  - EC2 commands (Linux box, release for timing):
    1. `cargo check --locked --workspace --tests` (0 warnings; touched runtime, java, cli tests).
    2. `cargo test --locked --no-fail-fast -p cobaltite-runtime`
    3. `cargo test --locked --no-fail-fast -p cobaltite-java --test run_records` and `-p cobaltite-java` (micro_focus and others; generated Java now has UFI025 in POINTS_OF_LOCKS, Unspecified.java unchanged)
    4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_record_locks --test mf_one_path`
    5. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified`
    6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test compile --test unit_test --test json` (two_runs full on Linux includes the /dev/full test)
    7. `cargo test --locked --no-fail-fast -p cobaltite-llvm -p cobaltite-native`
    8. possible failures to expect at first run: new two_runs expectations of exact stdout for UFI035/UFI037/UFI028 (status 23 etc), the guide message quotes, and any place where Java and Rust differ (entry layout, error text spacing).
  - Speed (after E, on release): repeat the 20:48 table (500,000 records of 80 bytes; READ loops for record sequential INPUT/I-O with AUTOMATIC/MANUAL; OPEN/CLOSE 20,000 times; run and Java; best of 3), and a keyed relative/indexed READ I-O AUTOMATIC loop alone and beside another run with I-O. Rust per READ now does: gate fcntl/LockFileEx, sync (metadata + positional read of entries), lock check (same-run table + other-run bytes), publish diff. Java does gate channel.lock + readStart. No simple saving found without losing the gate/entries check; if the numbers are worse than 20:48 by more than the gate, the candidates are: skip area clone on waiting (Rust read_on/read_key only clones when shared), avoid allocating ByteBuffer in Java readStart, and keep the side length in the header no (would still be a syscall). Record the numbers here; do not change semantics for speed.

## Result

**Plan (runtime-engineer, 2026-12-27; no code yet, nothing measured).** Which statement locks, frees or gets 9/068 is settled: done/T0666-mf-shared-record-store-locks.md, sections 1 to 6. It is the same between two runs as inside one.

**Does "written whole at CLOSE" stand with shared I-O? No.** Each run would write its own copy and lose the other's changes. Files a run has for itself stay as they are; only a relative or indexed file which others can have open I-O works as below.

1. **One file beside the data, `<name>.cobaltite-records`, the same bytes for run, compile and Java.** The leases of T0674 (`-lock`, `-shared`, …) stay and still decide 9/065.
   - Content (relative and indexed only): a header (version, organization, keys, record length; length and checksum of the data file), then one entry for each WRITE, REWRITE or DELETE: kind, number, record, checksum. The data file is not touched while anyone has it open.
   - Locks: byte ranges far behind the content (from 2^60), so that the mandatory locks of Windows hinder no reading. One byte is the gate, one byte is each record. Linux: `fcntl`, OFD locks in Rust and those of `FileChannel` in Java, which see each other (run_lock.rs relies on it today). Windows: `LockFileEx`. Java closes that file only when its last opening of the path ends, as POSIX drops all locks of a process at any close.
   - Which byte: relative the number, sequential the offset, indexed the number of the record in the order of the data file and then of the entries. All runs count alike, so no hash and no false 9/068.
   - The doubts UFI034 and UFI035 are bytes in ranges of their own, so the other run asks the point as today. UFI036 is only inside a run. SHARING without LOCK MODE (UFI033) is a mark of its own.
2. **Each I/O:** take the gate (a reader shares it), read the new entries, look at the lock, do it, add the entry, give the gate back. So a reader sees each change whole and never a half-written file. Cost: a few system calls, and the changes of others; not the whole file.
3. **CLOSE:** the last run which has the file alone writes the data file as today and removes the entries. It notes the new checksum before that, so a stop between the two steps is recognized. A reader who may not write leaves them.
4. **A killed run:** the system frees its locks. Its entries stay, so what had status 00 is kept (today all since OPEN is lost); a half entry at the end is cut off. The next OPEN reads them. If the data file fits neither checksum, OPEN is refused. **Every dialect has to look for left entries at OPEN**, else it reads old data.
5. **Waiting (READ WITH WAIT, RETRYLOCK):** give the gate back, pause (1 ms rising to 50 ms), do the READ anew, without limit (HRFLRHEXFH1T: ON repeats "until no lock is found"). No blocking wait on the byte: whoever gets it for a moment would give a third run a false 9/068. Two runs which wait for each other hang, as fhmusr of Object COBOL 4.1 says of RETRYLOCK ("deadlock or deadly embrace, and both programs appear to hang"); the guide tells it. Locked by the same run: refused as today.
6. **Record sequential I-O:** no entries, records stay in place; lock by offset, gate around READ and REWRITE, no reading ahead.
7. **From the review of T0674:** a writer with SHARING READ ONLY beside one which extends gets 9/065 by the mark `-writes`. The half record: not measured; from what I know of Linux it can happen on ext4 (the length grows page by page), and what is below the length is whole. So a reader which meets the end reads the last record again under the gate, and EXTEND writes under it.

**Pieces** (my working time; basis: T0674 and T0837 took 27 and 46 minutes; runs on the box extra)

| # | Piece | Size | min |
| --- | --- | --- | --- |
| A | ranges, gate and format in run_lock.rs and Java, each tested against the other | M | 25 |
| B | record sequential I-O in the three ways, with waiting; point 7 | M | 35 |
| C | relative and indexed: entries, numbers, CLOSE, killed run, in Rust (run, compile) | L | 40 |
| D | the same in Java | L | 35 |
| E | locks and waiting on C and D, refusal lifted; two_runs in mixed pairs, kill, full disk | M | 30 |
| F | docs, guide, version tables, en/zh/ja | S | 15 |

Together about 3 h (estimate was 2.5). A, then B; C and D together after A; then E, F. A+B can be merged alone. T0675 needs A and E only if its processes become real ones.

**Open points**
- Who is next when several wait: not named in the pages of T0666; the order is left open in the docs.
- UFI028 (record deleted by another after the READ; HRLHLHPDFB07, 80B) and UFI037 (RELATIVE KEY after 9/068; HRLHLHPDFB03) become reachable between runs. Same codes, new tests; the text of UFI037 says "of the run unit".
- RETRYLOCK=integer, RETRYTIME and RETRYOPEN of extfh.cfg (HRFLRHEXFH1T to 1V) stay refused; possible after E.
- No lock to be had, or a UNIX without OFD locks: as today, on with a warning. SORT USING of a shared file stays refused.
- NFS: untested; the entries and the locks are in one file so that a lock also refreshes what is read.

**Decided by the PM:**
- OPEN in every dialect looks once whether the file with left entries exists; measure what that costs.
- Programs other than ours which read the data file while it is shared see the state before the last CLOSE. The guide must say it (piece F, en/zh/ja).
- Code starts when T0674 is in main (batch 288): pieces A and B first.

**A and B, as written (not tested)**
- Programs of today: I-O of a record sequential file which two runs share goes on instead of being refused at OPEN. READ and REWRITE can then have 9/068, and READ WITH WAIT or with RETRYLOCK (RM too) waits without a limit; two which wait for each other hang.
- No refusal for programs which run on main. New: a shared sequential file (EXTEND and INPUT with AUTOLOCK too) has one more side file, `<name>.cobaltite-records`; where it cannot be made, the run goes on with the known warning.
- Still refused between runs: relative and indexed files (C to E), layouts which differ, SORT USING beside I-O, EXTERNAL programs which differ, versions without locks for records, and a file opened to share with all after a writer SHARING WITH READ ONLY (the table has 9/065; the second run cannot see the SHARING of the first).
- After the review: new refusal at OPEN beside a file of a later version (none exists yet), so no program of today is stopped by it. Where `-records` cannot be used, a second run with I-O is refused, as on main.

**A and B, measured** (release, 500,000 records of 80 bytes, 20,000 OPEN and CLOSE, best of 3, the box was busy with other work)

| | main | now | beside another run with I-O |
| --- | --- | --- | --- |
| READ, INPUT, no LOCK MODE, run | 1.96 s | 1.90 s | - |
| READ, INPUT, LOCK MODE AUTOMATIC, run | 1.92 s | 2.51 s | 5.1 s |
| READ, I-O, LOCK MODE AUTOMATIC, run | 3.00 s | 7.21 s | 5.2 s |
| READ, I-O, LOCK MODE MANUAL, run | 2.96 s | 5.86 s | 3.7 s |
| READ, INPUT, LOCK MODE AUTOMATIC, Java | 0.36 s | 1.87 s | 6.0 s |
| READ, I-O, LOCK MODE AUTOMATIC, Java | 1.89 s | not read | 6.5 s |
| OPEN INPUT and CLOSE, MF, no LOCK MODE, run | 4.59 s | 4.76 s | - |
| OPEN INPUT and CLOSE, MF, LOCK MODE AUTOMATIC, run | 3.39 s | 4.77 s | 2.0 s |
| OPEN I-O and CLOSE, MF, LOCK MODE AUTOMATIC, run | 3.03 s | 5.25 s | - |
| OPEN INPUT and CLOSE, GC, run | 0.98 s | 1.21 s | - |

Not measured: compiled programs.

**C to F, as written (not tested).** Piece C and D: relative and indexed files shared between runs keep their changes in `<name>.cobaltite-records` as header `cobrec2\n` and entries (write/rewrite/delete; number, length, bytes, checksum), applied under the gate on each I/O, in Rust (run, compiled) and Java with the same bytes; records are locked by the relative number or the indexed place in the data file and then of the entries; the last writer puts the changes into the data file at CLOSE, a reader leaves entries, a killed run's entries stay and a half entry at the end is cut off, CLOSE on a full disk leaves them for the next run, OPEN OUTPUT discards this version's side file. Every OPEN of every dialect looks at the side file: valid version 2 pending entries are refused in programs that cannot apply them, and a data file fitting neither state is refused. Piece E: relative and indexed files open together between runs with AUTOLOCK, FILESHARE, MS, RM or LOCK MODE; a third mark `.cobaltite-for-readers`; UFI025 at the tail; UFI033, UFI035, UFI036, UFI037 and UFI028 asked between runs; refusals lifted; new two_runs tests for mixed pairs, waiting, kill, full disk, descriptions, pending for GnuCOBOL, UFI033/35/36/37/28. Piece F: guide and execution/compatibility docs in en, zh, ja. No rules files changed (no hashes.tsv rows). Patch: `C:/Users/lhttjdr/.cobaltite/patches/T0844-CF.patch` on main cee675998. Nothing compiled or committed; EC2 commands and speed measurement are in the log at 03:36.

## Review

2026-12-27, reviewer: pieces A and B, read only, nothing compiled or run. A then B on 07a061646 is exactly the worktree. **RETURNED**, points 1 to 4; 5 is small.

1. **Wrong data (by reading, certain): a failure on `-records` also throws away the `-lock` which was had.** `one_path.rs`, closure `had` in `take`: `Err(e) => return Ok(Elsewhere::Unlocked(..))` drops lock, shared and mark; Java the same, `joinRuns` → `freeForRuns`.
   - Case: a full disk. The lock files are empty and can be made, but `enter(Area::Replaces)` writes 16 bytes and fails. Two runs with I-O and AUTOLOCK then both go on, each with a warning only, and lose each other's REWRITE. On main the first one has `-lock` alone and the second is refused. The same with a foreign or unwritable `-records`.
   - A third run which does not share the file gets it too, instead of 9/065. For INPUT there is no warning at all (`connection.rs` filters it), so such a reader reads without the gate and nobody is told.
   - To do: keep the lock. For I-O make it one for this run alone (`strengthen`) and go on; if others have it, refuse. INPUT and EXTEND keep at least what they have on main. `without_locks_for_records_the_run_goes_on_and_warns` tests one run only: add the second run beside it.
2. **Hang (by reading, certain; rare): two gates are taken in no fixed order.** `turn_to_read` and `rewrite` hold the gate of their own name, then `Held::is_locked` → `sets_of_runs`, and `publish`, wait for the gates of the other names in `Together::runs` (hard links). Two runs which each have both names open, one reading by the first and one by the second, wait for ever in `F_OFD_SETLKW` / `LockFileEx`; two Java runs on Linux can get EDEADLK instead, so status 30. Take all gates of `Together` first, in the order of their paths, in Rust and Java; or refuse hard links beside another run. With a test.
3. **A refusal without a test at its place:** REWRITE of a record whose lock in another run is in doubt (`rewrite_here`, `LockedBy::Unknown(_, true)`; Java `isLockedByRun(.., "REWRITE")`). The UFI033 to UFI036 cases of `two_runs.rs` only READ. Reachable: run 2 reads with MANUAL, run 1 then locks and fails, run 2 does REWRITE. Test at the default and with `unguaranteed`. Also `has_locks` / `differsForRuns`, "whether another run has it open cannot be found": no test; test it or make it an internal error.
4. **Paths between runs without a test,** though the docs say "by the same rules": COMMIT and ROLLBACK (`free_locks`), WITH LOCK ON MULTIPLE RECORDS (`publish(Some(at))`), WRITELOCK, STOP RUN and CANCEL with the file left open.
5. `docs/ja/dialects/compatibility/execution.md:994`: a space before `、` after `two_runs.rs`.

Doubts, not to fix before the run on the box:
- A run which the system stops while it has the gate stops all others without a limit; the gate of OPEN gives up after its tries.
- More than 128 runs with the same doubt on one record: status 30.
- `the_counter_of_the_guide`: 9 runs open and close 40 times each; OPEN gives up after 20 tries of 10 ms, so look for a chance 9/065 or refusal on a busy box.

Read and found right: offsets, slots, areas and layout numbers equal in Rust and Java; own bytes left out of every question; one channel for each path in Java, so no POSIX lock is lost by a close; OFD locks in Rust; join against removal (`x`); the lock is published before the gate is given back; READ and REWRITE of I-O and the append of EXTEND are whole under the gate; the buffer of a reader is dropped by `changes`; CLOSE and a killed run free the locks; WITH WAIT gives the gate back between tries. No compile error found by reading. No other change of status against main found than those the table gives (refused before, now 00 or 9/065). Inventory lines right; en, zh and ja say the same; no task ids; the compatibility table fits.

Format for C to F: the byte ranges can stay. Two things to settle in C: (a) `Member::drop` / `leave` removes the file when the last run leaves, which must not happen while entries are in it; (b) a file with entries needs another magic than `cobrec1`, else a build with only A and B takes it for its own and removes the entries.

### Second look, 2026-12-27 18:51

Reviewer: the renewed patches (A then B give tree 8fdadc01, the worktree), the difference to c639c9dd in full; by reading only. **RETURNED** for point 6; 7 and 8 are small.

Points 1 to 5: done, each with its test. Doubts: the stopped run is in the guide with a test; the counter test keeps one run open; more than 128 runs with one doubt stays as it is, accepted.

6. **Java on Linux and macOS loses all its locks at each OPEN (new, certain by the documentation of `FileLock` and by POSIX).** `isTakenFromRuns` calls `RunRecords.isOfLaterVersion(place)` after `joinRuns`. That opens a second channel on `<name>.cobaltite-records` and closes it, and closing any descriptor of a file drops all `fcntl` locks of the process on it: the areas and the records locked by this and by earlier files of the run.
   - Case: a Java run opens I-O with AUTOLOCK. Its bytes for Open, Replaces and Locks are gone at once. Another run finds nobody: no 9/068 for what was locked before, readers keep old buffers, no refusal for other layouts, and the last run to leave removes the file while the Java run still has it. A second OPEN in the Java run frees the records which the first one had locked.
   - To do: where `JOINED` has the path, read the beginning by its channel (or skip the look, as `join` has just looked), and open a channel only if this run has none. Rust is not concerned (OFD locks), nor Windows. The mixed pairs of `two_runs.rs` should show it on Linux; add to `run_records.rs` of cobaltite-java: join, `isOfLaterVersion`, then Rust still finds the area.
7. Rust and Java differ for OPEN INPUT of an OPTIONAL file which is not there beside a `cobrec2`: Rust refuses, Java returns 05 before the look (`open`, `wasMissing && isInput`). Make them the same.
8. Order of the gates, names which are not ASCII on UNIX: Rust compares the raw bytes, Java the UTF-8 of the decoded name. With a Shift_JIS or EUC locale, or names which Java cannot decode, the order can differ, so a Rust and a Java run could still wait for each other (both names of a hard link have to be such). Compare the raw bytes in Java, or tell the limit in the comment.

The questions:
- Order of the gates: the same for relative paths, links to files and folders, and `..`, as both sort the resolved absolute path; on Windows the prefix `\\?\` of Rust is before every name, so it changes nothing, and both have the case of the disk. Not the same with drives made by `subst`, if one name goes by the drive and the other one does not (not worth code). No gate is taken outside the order while others are held: found none.
- `-records` fails: right in both. I-O keeps or takes `-lock` alone, else it is refused; INPUT, EXTEND and lines keep it shared and warn. No update is lost. A run of I-O which can join beside one for INPUT without records goes on; that reader was warned.
- The look at each OPEN in dialects without these locks: nothing writes `cobrec2` today, so it changes no result now. It is needed once C keeps entries, as a GnuCOBOL program would else read old data, and a build with only A and B would do so silently. So keep it; it is what the PM decided. Cost: resolving the path and one open which fails, for each OPEN; measure it as noted.
- Can it stop a program which runs on main: only if a file `<name>.cobaltite-records` begins with `cobrec` and not with `cobrec1` and a line feed. A folder or file which cannot be read, a folder of that name, any other text, an empty file, /dev/null: the program goes on (read, not run). One odd case: a FIFO of that name would block the OPEN.

- 2026-12-27 20:48 pm: A and B go into batch 289; C to F paused by the user. When resuming, look at the speed too: AUTOMATIC I-O of 500,000 READs 3.0 to 7.2 s, Java AUTOMATIC INPUT 0.36 to 1.87 s (rough).

### Commits b1fb5d8e9 and ca0aadf00 against the reviewed patches (2026-12-27 21:01): PASS

By reading; nothing was built or run. b1fb5d8e9 is T0844-A.patch without any difference.

- The page says so: format 1 (record sequential) of HRLHLHPDFB03 in Visual COBOL 2.3 Update 2 has WITH [KEPT | NO] LOCK and WAIT only, and its rule on IGNORE LOCK is for formats 3 and 5, relative and indexed files.
- It was refused on main too: mf_one_path.rs:711 and :712 have the message for a sequential file, with and without LOCK MODE IS MANUAL. So no program stops now that ran.
- What went out is only the code for UFI034 between runs, in Rust and Java. UFI034 inside a run unit stays for relative and indexed files, with its cases (mf_record_locks/cases.rs:575, compile.rs:715).
- No other case is lost: the locks of the second record are now looked at with NODETECTLOCK, for COMMIT, ROLLBACK, CANCEL, several locks, WRITELOCK and STOP RUN. UFI033, UFI035 and UFI036 stay.
- The guide has a row of its own for two runs, and a test compares its message; en, zh and ja say the same.

- 2026-12-27 21:43 pm: pieces A and B merged with batch 289, main 3d3c97cf4; the rest is paused by the user.
