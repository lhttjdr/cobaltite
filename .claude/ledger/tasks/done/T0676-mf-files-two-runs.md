---
id: T0676
title: Micro Focus - two separate cobaltite runs that update one relative or indexed file lose updates silently
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
started: 2026-12-26 17:31
updated: 2026-12-26 19:07
actual_min: 53
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0676-files-two-runs
branch: t0676-files-two-runs
commits: [529e74716]
depends: [T0628]
---

## Brief

From reading the code, not run: each run holds the file in memory and rewrites it at CLOSE, so the later CLOSE overwrites the other's updates without a message. First show it with a test of two processes. PM decision: never a silent loss. Take an operating system lock at OPEN, so that the second run gets the status the sharing table gives (9/065 for the exclusive default); where the pages allow sharing between runs, refuse with a message until the store can be shared. Same for Java and compiled programs. Look at Linux and Windows, at a lock left by a killed run, and at other dialects with the same files. T0670 (DAM and TAM) can use the same lock. Goes before T0666 if both are ready.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time
- 2026-12-26 17:31 → 2026-12-26 17:45 runtime-engineer (14 min)
- 2026-12-26 17:50 → 2026-12-26 17:58 runtime-engineer (8 min, after the review)
- 2026-12-26 18:01 → 2026-12-26 18:02 runtime-engineer (1 min, after the second review)
- 2026-12-26 18:37 → 2026-12-26 19:07 runtime-engineer (30 min, EC2 round)

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 runtime-engineer: started; read the brief and the research of T0666.
- 2026-12-26 17:45 runtime-engineer: pages. Between runs every level is settled, so UFI024 (same run unit) does not apply: fhmusr 6.2.1 and 6.2.2 of Object COBOL 4.1 (I-O, OUTPUT, EXTEND exclusive by default, 9/065), main.1.html and "Detection of multiple OPENs" of changes.1.html of COBOL 3.2 (requests of a different run unit were always verified). No new point to register.
- 2026-12-26 17:45 runtime-engineer: design: the lock is on a file beside the data (`<name>.cobaltite-lock`), as CLOSE replaces the data file by rename and Windows locks are mandatory (same reason as cobaltite-mcs journal.rs). On UNIX by fcntl through libc, not std: std locks with flock, which the lock of Java (fcntl) does not see. libc is in Cargo.lock already.
- 2026-12-26 17:45 runtime-engineer: code, tests and docs (en, zh, ja) written; nothing compiled or run (box off). Patch C:/Users/lhttjdr/.cobaltite/patches/T0676.patch (21 files, on bcccd3e02), worktree uncommitted. progress 70: all steps of the brief but compiling, testing and committing. state blocked: needs EC2.
- 2026-12-26 17:58 runtime-engineer: findings 1 to 7 of the review fixed in the code, tests 8 and 9 and others added, docs changed (en, zh, ja), patch renewed (21 files). Nothing compiled or run (box off). progress 75: writing and one review done; compiling, testing, second review and commit are left. state blocked: needs EC2.
- 2026-12-26 18:02 runtime-engineer: points A and B of the second review done in Rust, Java, tests and docs (en, zh, ja); patch renewed (21 files). Nothing compiled or run (box off). progress 80: only compiling, testing, the reading of the final diff and the commit are left. state blocked: needs EC2.
- 2026-12-26 19:07 runtime-engineer: tested on EC2 and committed as 529e74716. The first run showed 3 failures: two mistakes in the tests, and one real race (Result, "EC2 round"), fixed. Main's runtime with the same tests: one record lost in the first round of many_runs_at_once, and the second OPEN I-O has 00. progress 95: the reading of the final diff is left. state review.

## Result

Committed as 529e74716, tested on EC2. The defect is shown: with main's runtime `many_runs_at_once_...` loses a record in its first round, and in `updates_of_two_runs_...` the second run opens the file I-O with 00 while the first has it.

EC2 round, beyond compile fixes (to read again):
- **A race in the lock, found by `many_runs_at_once_...`** (2 of 13 runs of 5 rounds lost a record). Java replaced the file with REPLACE_EXISTING, which removes the old one first. `OnePath::take` and `isTakenFromRuns` asked "exists" and "is a file" in two calls, so in that moment a run took the path for no regular file and went on without a lock. Now both look once (`metadata`, `isOtherThanFile`), and Java moves with ATOMIC_MOVE. After it: 0 of 12 and 0 of 25 runs of 10 rounds. The cause is read from the code and fits the counts; it was not traced.
- Tests: `rules()` gives the versions their storage rules and platform; a name used for two programs in `a_reader_which_writes_too_...`; 10 rounds in place of 5, which also must not warn.
- Docs: task ids taken out of the new paragraphs; the anchor is `mf-two-runs`.

Passed: cobaltite-runtime 173; two_runs 18, nothing skipped; mf_one_path 14; micro_focus_3_2_files 6 (1 ignored); Java micro_focus 100, keyed_and_sorted 16; compile 23; opentp1 45; manual_pages 3; unspecified_files 5. `cargo check --workspace --tests`: no warnings. Not run: the whole suite.


- **Rule**: a relative or indexed file of Micro Focus is locked from OPEN to CLOSE, shared for INPUT, else exclusive. The second run gets 9/065 by Table 14-3, in every version. With AUTOLOCK, FILESHARE or MS in both runs the second OPEN is refused (needs record locks, T0672). SORT USING/GIVING too.
- **No new code registered**: the pages state it for every level; before 10 it is the sentence of `changes.1.html` ("Previously, requests from a different run unit only were verified"), cited in the evidence.
- **Lock**: `crates/cobaltite-runtime/src/run_lock.rs` (usable for T0670), rule in `OnePath::take`, called by `Connection::open_at` (run and compiled); `RunLock` in KeyedFile.java.
- **Dependency**: libc for cobaltite-runtime on UNIX, already in Cargo.lock (one line added by hand). std locks with flock on Linux, which Java's fcntl lock does not see.

After the review:
1. Java looks whether the file is missing only after it has the lock. In both, making a missing file never empties one.
2. CLOSE writes the file to which a symbolic link leads. **This is so in every dialect** (before, the link was replaced by a file); no page or measurement was used for it.
3. No lock: OPEN OUTPUT does not empty the file, CLOSE replaces it.
4. Hard links: not solved, as CLOSE gives the name a new file and so parts them; the docs say it, and a test pins it.
5. Java: the second file of a run also keeps `.cobaltite-shared`.
6. A run which has `.cobaltite-shared` only for a moment is waited for, up to about 0.2 s; after that the OPEN is refused. A machine which stalls longer can still give the refusal in place of 9/065.
7. After a lock was changed, the byte in the file is looked for again. If the lock was lost, a later OPEN of the path in that run gets 9/065 in Java until the first file is closed; in Rust it takes a new lock and can succeed. Both are safe.
- No lock possible (PM decision): one warning for each file on stderr, but for INPUT, and the program goes on. The only refusal left is AUTOLOCK, FILESHARE or MS in both runs, also where `.cobaltite-shared` cannot be had.
- Second review, A: CLOSE writes the file in place where the new file cannot be made beside it for lack of permission (`write_in_place`, `writeInPlace`): whole contents, length, sync. **In every dialect**: without a lock and a warning in the others, where main gave 30 for changes in a closed folder. It is not atomic, as the docs say.
- Second review, B: INPUT without a lock is silent and does not enter `WARNED`; `UNAVAILABLE` is the second set, for the waiting.
- Small points: a dangling link at the name of the lock no longer loops; "access denied" for a name being deleted on Windows is tried again.
- New results by the manual: a reader beside a run with I-O gets 9/065.

EC2 (`ec2.sh t0676-files-two-runs '<cmd>'`):
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-runtime` (run_lock, one_path, keyed, configuration)
3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs -- --nocapture` (look for "Skipped"; needs clang, javac and a user who is not root)
4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_one_path --test micro_focus_3_2_files`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test keyed_and_sorted`
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test opentp1`
7. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified_files`

Not covered by a test: a file system without locks (other causes of the same warning are), two different accounts, finding 1 for certain (`many_runs_at_once_...` can only hit the window by chance), finding 7 in Java. Windows: two_runs runs with the suite on GitHub after a push, without the tests of links and closed folders.

## Notes for others
- 2026-12-26 17:45 runtime-engineer: other dialects (GnuCOBOL, IBM, Fujitsu, ...) have the same store without a lock and still lose updates between two runs silently; nothing changed for them, as no page was read. Possible task: GnuCOBOL can be measured with cobc.
- 2026-12-26 17:45 runtime-engineer: sequential files are not locked between runs, nor is a path which one run has as keyed and another as sequential. For T0674.
- 2026-12-26 17:45 runtime-engineer: for T0667: `is_exclusive` in `OnePath::take` (and `isTakenFromRuns` in Java) goes by the mode alone; LOCK MODE IS EXCLUSIVE with INPUT has to make it exclusive.
- 2026-12-26 17:45 runtime-engineer: the refusal of same_proc_excl_detection=TRUE said "locking files between run units is not done here"; now "these checks inside the run unit" (configuration.rs, docs).

## Review

2026-12-26 reviewer: **RETURN**. By reading only (bcccd3e02 + uncommitted); nothing compiled or run. No compile error found in Rust or Java.

Confirmed from the code:

1. **Java empties a file which another run has just made** (`KeyedFile.java:649`, `:655`-`:664`). `wasMissing` (`Files.notExists`) is computed before `isTakenFromRuns`. Two runs OPEN I-O a file which is not there (OPTIONAL-FILE: it is made). Java run B finds it missing; run A takes the lock, makes the file, writes, CLOSEs, frees; B gets the lock and `Files.write(path, new byte[0])` empties it: A's records are gone, B has 05. The window is short, but the first load of `RunLock` and the 10 ms pauses are in it. Rust looks after the lock (`keyed.rs`, `try_exists` in `open`). Fix: compute `wasMissing`/`isMissing` again after the lock.
2. **Symbolic link: the lock is at the target, but CLOSE replaces the link** (`run_lock.rs:49` `beside` against `keyed.rs` `save`, `rename(&new, &open.path)`; Java `save`, `Files.move`). The replacing is on main already, but the goal and the comments of `beside` and `Taken::Impossible` do not hold with it.
   - Link in a writable folder, data in a folder without write permission: `take` is `Impossible`, so no lock. Runs A and B open the link I-O, both CLOSE with 00, and B's rename undoes A's update: the defect of this task, still silent. "So it cannot replace the data either" (`run_lock.rs:42`) is wrong here.
   - Both folders writable: A updates by the link, which becomes a file of its own; a run which uses the real name never sees A's update.
   - Fix: `save` writes beside, and renames over, the resolved path, in both runtimes; test with a link in each way.
3. **`Impossible` lets OUTPUT through** (`one_path.rs:280`, Java `IMPOSSIBLE`). The folder cannot be written, the data file can: run A has it open, run B's OPEN OUTPUT gets 00 and truncates it in place (`std::fs::write(path, [])` / `Files.write`), where the table and the new docs say 9/065 and "nothing happens to the file". `a_folder_which_cannot_be_written` tests only INPUT and I-O. Without a lock, OUTPUT at least has to be refused.
4. **Hard links are not covered, the docs say they are** (`run_lock.rs:49`). The new section of `execution.md` refers to the table of "Two files ... on one path", whose list counts a hard link on UNIX as the same file (`is_same` goes by inode). Between runs the lock goes by name: both OPENs get 00, and CLOSE parts the two names. Handle it or say it in the docs (en, zh, ja).
5. **Java loses `.cobaltite-shared` too early** (`KeyedFile.java`, `isTakenFromRuns`, branch `own != null`). F and G of one run, both AUTOLOCK INPUT; G gets `own.another()` but no `sharedLock`. CLOSE F frees the shared lock while G is open. Another run with AUTOLOCK I-O then gets 9/065 in place of the refusal; in Rust the `Rc<Lease>` keeps both. Java and Rust differ.
6. **Two AUTOLOCK runs that come at once can be refused wrongly** (`one_path.rs:272`-`:287`, same in Java). A run without AUTOLOCK holds the file; B and C, both AUTOLOCK, open it at the same time. While B has the shared lock for a moment, C's exclusive probe is `Busy` at once (an exclusive `take` does not try again), so C ends with exit 3 "which another run has open: with AUTOLOCK ..." in place of 9/065.
7. **`strengthen` can go on with a removed lock file** (Java `RunLock.strengthen` on every system, Rust on Windows): the lock is given back and taken again. If another run takes, deletes and frees the file in between, `lock(true)` succeeds on the file without a name, and a third run locks a new one: two writers. `lock(false)` failing is ignored too. Only with UFI024 `unguaranteed`, in a very short window. Fix: check the length after the lock, as `take` does.

Tests missing:

8. Java has its own implementation of the lock which files of one run share (`TAKEN`, `another`, `users`, `strengthen`), and no test reaches it; `one_path.rs` tests only Rust. Needed in `two_runs.rs`, for each way: a run with two files INPUT on one path which closes one of them, beside a second run with I-O; and the same with UFI024 `unguaranteed`.
9. No test has two runs which name the file differently (link, `sub/../data`), so nothing shows that Java `beside` gives the place of Rust `beside`.

Doubts and small points:

- Two readers which CLOSE at the same moment each see the other's lock, so nobody removes the empty file (`run_lock.rs:190`). Harmless, but the docs say the last run removes it.
- `opened` loops for ever, in both, if `<name>.cobaltite-lock` is a dangling symbolic link (NotFound, then AlreadyExists).
- On Windows, `create_new` can get "access denied" for a name which is being deleted; that is taken as `Impossible`, so the file opens without a lock. Not tested, no Windows run planned.
- Works on main, refused now: a file system without locks; a lock file name over the limit of 255 bytes; INPUT on a read-only medium or folder with a lock file left there that cannot be opened for writing. Say it in the Result. A reader beside a run with I-O now gets 9/065; that is by the manual.
- Levels before 10: accepted from one sentence of 3.2 ("previously"), as the evidence says openly. PM: is that enough without a registered point?
- "Sequential files are not locked between runs yet" (en, zh, ja) reads as open work; drop "yet" or cite the task.

In order: Linux OFD locks and Java's fcntl locks see each other, Windows uses LockFileEx in both; the data is read after the lock in Rust and in Java (but finding 1); the lock is freed after `save` on CLOSE, and with the process when it is killed; an OPEN which fails frees it; Cargo.lock goes with Cargo.toml; en, zh and ja changed together; no comparison with vendor compilers.

### Second review

2026-12-26 reviewer: **RETURN**, for A and B only. By reading (bcccd3e02 + uncommitted); nothing compiled or run. No compile error found.

Findings 1 to 7:

- 1 fixed: Java looks for the file after it has the lock, and making a missing file never empties one, in both.
- 2 fixed: `open.path` and `realPath` are the resolved path, so the new file is written beside the target and renamed over it there: same folder, atomic. No lock at the target now also means no CLOSE there (30).
- 3 fixed: no lock, no truncation at OPEN OUTPUT; but see A.
- 4 stated in the docs (en, zh, ja) and pinned by `hard_links_are_two_files_between_runs`.
- 5 and 6 fixed, each with a test. The rest of 6 (more than about 0.2 s) ends in a refusal, not in a loss.
- 7 fixed: the byte is looked for after the change. Rust differs from what the Result says: after `Lost` a later OPEN takes a new lock on the new file and can succeed (`one_path.rs`, `Ok(false) => {}`); Java gives 9/065. Both are safe. Correct the sentence.
- 8 and 9: the tests are there, for each way beside each. They reach the shared lock of Java, `strengthen`, and `beside` of both sides.

To do before the commit:

A. **OPEN OUTPUT and CLOSE without WRITE, in a folder closed to the run, data file writable** (`keyed.rs` `is_kept`, Java `isChanged = ... unlocked != null`). A program which empties a file this way did it right on main (00, 00, empty file); now CLOSE gives 30 and the old records stay. It is told, not silent, but it is a right program that fails. No test has this case, and the docs do not name it. Either empty the file in place at CLOSE when nothing was written and the rename is not possible, or keep it by PM decision; with a test and a sentence in the docs either way.
B. **The PM decision on INPUT is not in the code.** When it is written:
   - INPUT must not enter `WARNED`: that set decides whether the warning is given, so a later OPEN I-O of the same file would be silent, and that would hide a loss.
   - `WARNED` also decides that later OPENs do not wait again. Keep a second set for that, or each OPEN INPUT beside a lock file that cannot be opened waits about 0.2 s.
   - INPUT still has to try for the lock and to give 9/065 when it is busy; only "no lock can be had" is silent.
   - `a_long_name_or_a_closed_lock_file_warns` and `a_folder_which_cannot_be_written` expect the warning for INPUT and have to change. Add INPUT and then I-O in one run: one warning. Docs in en, zh and ja.

Questions of the PM:

- **Does a silent INPUT hide a loss?** No lost update: a run with INPUT writes nothing, and each run that writes has the lock or warns. What stays silent, as on main: the reader does not keep writers away and can have old records, or none if it opens while another run has the file OUTPUT, with 00 in place of 9/065. The docs should say this in one sentence.
- **Programs which wrote right on main and fail now:** A; and, in every dialect, a link in a writable folder to data in a folder closed to the run: main gave 00 and put the data in the place of the link, now CLOSE gives 30 and the changes are not written. The second follows from the accepted change; it is tested for Micro Focus only. OPEN OUTPUT with WRITE in a closed folder failed on main too (30, and the file was emptied), so it is better now.
- **Other dialects:** apart from the link, one more change: if another run makes an OPTIONAL file between the look and the OPEN, its records are read and not emptied. Statuses and the order of the checks are the same. The path is fixed at OPEN, so a change of folder before CLOSE no longer matters. The docs tell the link only in the section of Micro Focus; a line where files of all dialects are described would be found by others. No measurement backs it; cobc could be measured.

Not covered, as the author says: a file system without locks, two accounts, `Lost` in Java. Windows runs only the tests without links and closed folders.

### Final review

2026-12-26 reviewer: **PASS**, commit 529e74716, by reading; the test counts are the author's.

- The race: closed. `take` (`one_path.rs`) and `isOtherThanFile` look once; "not there" and every other error lead to the lock, not past it. The explanation fits: REPLACE_EXISTING removes the target before the rename on UNIX.
- Replaced between look and lock: harmless. The lock goes by the name, which stays, and the data is read after the lock.
- Missing file: `resolved` gives the same name whether the file is there or not; whether it is missing is asked again under the lock.
- ATOMIC_MOVE not supported: source and target are in one folder, so not expected. If it fails, CLOSE gives 30, the old file stays and the new one is deleted: told, not silent.
- Points A and B of the second review: done, in both runtimes, with tests and docs (en, zh, ja).

Doubts, none blocks:

- Windows, not run: the look of a waiting run (`metadata`, `canonicalize`, `toRealPath`) can have the file open for a moment while the holder's CLOSE renames over it. If Windows refuses that, CLOSE gives 30 and the update is not written: told, and the old file stays. Neither `save` tries again. `many_runs_at_once_...` on Windows would show it; if it does, try the rename again for a moment.
- Other dialects, folder closed to the run: main gave 30 for changes, now CLOSE writes in place. Two such runs can undo each other's changes without a message, as they already can in an open folder. Belongs to the note on other dialects.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
