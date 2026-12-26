---
id: T0676
title: Micro Focus - two separate cobaltite runs that update one relative or indexed file lose updates silently
state: running
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
started: 2026-12-26 17:31
updated: 2026-12-26 17:45
actual_min: 14
progress: 70
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0676-files-two-runs
branch: t0676-files-two-runs
depends: [T0628]
---

## Brief

From reading the code, not run: each run holds the file in memory and rewrites it at CLOSE, so the later CLOSE overwrites the other's updates without a message. First show it with a test of two processes. PM decision: never a silent loss. Take an operating system lock at OPEN, so that the second run gets the status the sharing table gives (9/065 for the exclusive default); where the pages allow sharing between runs, refuse with a message until the store can be shared. Same for Java and compiled programs. Look at Linux and Windows, at a lock left by a killed run, and at other dialects with the same files. T0670 (DAM and TAM) can use the same lock. Goes before T0666 if both are ready.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time
- 2026-12-26 17:31 → 2026-12-26 17:45 runtime-engineer (14 min)
- 2026-12-26 17:50 → (open) runtime-engineer

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 runtime-engineer: started; read the brief and the research of T0666.
- 2026-12-26 17:45 runtime-engineer: pages. Between runs every level is settled, so UFI024 (same run unit) does not apply: fhmusr 6.2.1 and 6.2.2 of Object COBOL 4.1 (I-O, OUTPUT, EXTEND exclusive by default, 9/065), main.1.html and "Detection of multiple OPENs" of changes.1.html of COBOL 3.2 (requests of a different run unit were always verified). No new point to register.
- 2026-12-26 17:45 runtime-engineer: design: the lock is on a file beside the data (`<name>.cobaltite-lock`), as CLOSE replaces the data file by rename and Windows locks are mandatory (same reason as cobaltite-mcs journal.rs). On UNIX by fcntl through libc, not std: std locks with flock, which the lock of Java (fcntl) does not see. libc is in Cargo.lock already.
- 2026-12-26 17:45 runtime-engineer: code, tests and docs (en, zh, ja) written; nothing compiled or run (box off). Patch C:/Users/lhttjdr/.cobaltite/patches/T0676.patch (21 files, on bcccd3e02), worktree uncommitted. progress 70: all steps of the brief but compiling, testing and committing. state blocked: needs EC2.

## Result

Uncommitted, not compiled, not tested. The defect itself is still read from the code: `other_dialects_are_as_before` shows the unlocked store in GnuCOBOL programs, `updates_of_two_runs_...` the fix.

- **Rule**: a relative or indexed file of Micro Focus is locked from OPEN to CLOSE, shared for INPUT, else exclusive. The second run gets 9/065 by Table 14-3, in every version. With AUTOLOCK, FILESHARE or MS in both runs the second OPEN is refused (needs record locks, T0672). SORT USING/GIVING too.
- **No new code registered**: every level is settled by a page (log); UFI024 is about one run unit.
- **Lock**: `crates/cobaltite-runtime/src/run_lock.rs` (usable for T0670), rule in `OnePath::take`, called by `Connection::open_at` (run and compiled); `RunLock` in KeyedFile.java. An empty file `<name>.cobaltite-lock` beside the data (and `.cobaltite-shared` with AUTOLOCK etc.), removed by the last holder.
- **Dependency**: libc for cobaltite-runtime on UNIX, already in Cargo.lock (one line added by hand). std locks with flock on Linux, which Java's fcntl lock does not see.
- **Killed run**: the system frees the lock; the empty file stays until the next run.
- **Windows**: LockFileEx by std and by Java; written from the documentation, no Windows test run is planned on EC2.

EC2 (`ec2.sh t0676-files-two-runs '<cmd>'`):
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-runtime` (run_lock, one_path, keyed, configuration)
3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs -- --nocapture` (look for "Skipped")
4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_one_path --test micro_focus_3_2_files`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test keyed_and_sorted`
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test opentp1`
7. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified_files`

Not covered by a test: a file system without locks (refused with the error of the system), Windows, and two users of different accounts.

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
