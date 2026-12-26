---
id: T0641
title: "Micro Focus: two files of one run unit open at once on the same path overwrite each other silently"
owner: manual-researcher, then runtime-engineer
priority: high
size: M
estimate_h: 1.0
actual_min: 51
progress: 100
commits: 6b4ba0156
state: merged
updated: 2026-12-26 10:02
worktree: ../koopa-rs-t0640-mf-printer-pipe
branch: t0640-mf-printer-pipe
depends: T0638, T0607
claims: crates/cobaltite-interp/src/files.rs (open), Java file runtime, docs of file sharing
---

## Brief

From the review of T0638: any two SELECTs that resolve to one path (LPT1 too) and are open together lose data with status 00. COBOL 3.2 documents no check inside a run unit by default; later versions were not searched. Find what the MF manuals say (file status 9/065, 9/068, OPENMODE, sharing, LOCK MODE, AUTOLOCK, the file handler's page on a file opened twice in a run unit), then do it or register a point (refuse by default). T0607 has a check between the processes of a run (not_open_elsewhere): reuse it.

## Time

- 2026-12-26 06:03 → 06:24 runtime-engineer (21 min; stopped by the usage limit)
- 2026-12-26 08:28 → 08:31 runtime-engineer (3 min)
- 2026-12-26 08:41 → 08:44 reviewer (3 min)
- 2026-12-26 08:54 → 08:56 reviewer (1 min)
- 2026-12-26 09:01 → 09:03 reviewer (1 min)
- 2026-12-26 08:47 → 08:54 runtime-engineer (3 of 7 min, together with T0640; review)
- 2026-12-26 08:56 → 09:01 runtime-engineer (4 of 5 min, T0640 and T0641 together; re-review)
- 2026-12-26 09:32 → 10:02 runtime-engineer (15 of 30 min; EC2 round, both tasks)

## Log
- 2026-12-26 06:22 runtime-engineer: manuals and web searched, record in docs/evidence/README.md#mf-one-path-t0641. 4 pages of VC 2.3 U2 and the old KB 14631 fetched into reference/ of the main checkout (README row and SHA256SUMS in the worktree). Google 429 and DuckDuckGo without results, not bypassed.
- 2026-12-26 06:24 runtime-engineer: code in runtime (one_path.rs), interp, native, ir, rules and Java; UFI024 registered; docs en/zh/ja, totals 374 points, 597 rows.
- 2026-12-26 08:31 runtime-engineer: tests for interp, Java, rules and compile written. Checked only: rustfmt parses every Rust file touched, git diff --check, cited pages are named in tests. NOTHING WAS COMPILED OR RUN. Basis of 80 %: all but the EC2 round; about 0.3 h left with the box.
- 2026-12-26 08:54 runtime-engineer: LOCKING of MS is looked at (SELECT, OPEN and the default), refused at the OPEN where records would be locked; run, native (cbl_open has one more argument), Java, tests, docs. OPTIONAL files: by reading, the path is held already, as Micro Focus creates the file at OPEN; now tested and in the docs. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-T0641-review2.patch. Checked only: rustfmt parses every Rust file touched, git diff --check, 374 points, 597 rows. NOTHING WAS COMPILED OR RUN.
- 2026-12-26 09:01 runtime-engineer: the check in externals.rs is gone. A connection keeps how each called program shares an EXTERNAL file (OnePath.shares is a list), added when the program is called first: interp connector, native load (ProgramMeta.external_shares, Meta VERSION 33), Java sharesFile (for a contained program at the start of run()). Tests: external_files_shared_in_two_ways_* (interp, Java), one-path-external-mf (compile). Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-T0641-review3.patch. Checked only: rustfmt parses, git diff --check. NOTHING WAS COMPILED OR RUN.
- 2026-12-26 10:02 runtime-engineer: EC2 round, commit 6b4ba0156. cargo check --workspace --tests: 0 warnings. All suites of runtime, rules, ir, semantics, interp, java (660), llvm, native, graph, lint; cli --test compile, unspecified, json, unit_test (65, nothing skipped): all pass. No older test changed its value by 9/065. Pipe and one-path tests 5 times on 4 processors with 16 busy loops: 215 of 215; no process left. Not run: golden full, NIST, the other cli tests (merge batch).
  Found by the tests and fixed: PRINTER-1 is two tokens in the tree, so ASSIGN TO PRINTER-1 was refused, and a word after it was "not defined" (cobaltite-ir files.rs, cobaltite-semantics resolve.rs); the points in pipes.rs were asked for by a helper which the registry scan does not see (renamed to decide); an unused parameter of open_pipe; two tests had the section name D, a debugging line in free format.

## Result

State: ready to merge, commit 6b4ba0156 in t0640-mf-printer-pipe; tests in the log of 10:02.

- The manuals settle it for Net Express 3.0 / Server Express 1.0 and later, 2.3 Update 2 included: only two files for INPUT share a path; any other OPEN gets 9/065 and leaves the file as it was (HRLHLHCPRO01U019, HRLHLHPDFA07, BKFHFHSHAFS002, BKFHFHSHAFS012; tunables HRRTRHRTCF0S and GUID-0DC41FD2, both TRUE by default; old KB 14631 describes this very case). Run, native and Java, SORT USING/GIVING, LPT1, other programs of the run unit, symbolic and hard links.
- COBOL 3.2, Object COBOL 4.1, levels up to 10: not checked by OPEN, and no page tells what the records become: UFI024, refused by default, `unguaranteed` opens both.
- AUTOLOCK and FILESHARE were accepted without effect; now two files which they let share a path (INPUT, I-O, EXTEND, not both INPUT) are refused at the OPEN, as record locks are not done.
- Programs which got 00 before now get 9/065: watch the whole suite for Micro Focus tests which open one path twice.
- MS: two relative or indexed files with LOCKING IS AUTOMATIC (the default) or MANUAL are refused in the same way (HRLHLHDMSO01U913); sequential files, LOCKING IS EXCLUSIVE and NO LOCKING (HRLHLHDMSO01U914) keep 9/065.
- An EXTERNAL file whose programs differ in AUTOLOCK, FILESHARE, MS or LOCKING is one file as before. Only an OPEN whose result depends on it is refused (9/065 by one program which was called, both open by another).
- Left as it was: two OPENs for INPUT get 00 with LOCKING IS EXCLUSIVE too; that is T0651.
- A missing OPTIONAL file which I-O or EXTEND creates holds its path (9/065 for the next OPEN).
- A device (/dev/null) and a missing OPTIONAL file opened for INPUT do not count; no page defines "the same path".

EC2, each by `ec2.sh t0640-mf-printer-pipe '<cmd>'`, besides those of T0640:
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-ir`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp` (all: mf_one_path, and any test which opens a path twice)
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified --test keyed_and_sorted`
5. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified` (new programs one-path-mf, one-path-locking-mf, one-path-external-mf; look for "Skipped")
Patch order on 43bb80a51: T0640-alone, T0641-on-T0640, T0640-review-on-T0641, T0640-T0641-review2, T0640-T0641-review3 (same folder; the worktree has them all).
Filter: `test result|FAILED|panicked|error:|overflow|signal|Skipped`.

## Notes for others
- 2026-12-26 08:31 runtime-engineer: possible tasks: same_proc_excl_detection=TRUE of COBOL 3.2 (refused now) could give the same 9/065; SHARING and LOCK MODE of Micro Focus with record locks inside the run unit.
- 2026-12-26 08:31 runtime-engineer: paths beyond the claims: cobaltite-runtime, cobaltite-native, cobaltite-ir, cobaltite-rules (options.rs, unspecified/files.toml), docs of the registry, reference/.
- 2026-12-26 04:19 pm: created from the review of T0638.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0640-mf-printer-pipe, code first without the box (batch 280).
- 2026-12-26 08:30 pm: agent stopped by the usage limit (06:2x to 08:30, downtime); resumed.
- 2026-12-26 09:00 pm: written; sent to the MF files reviewer.

## Review

2026-12-26 08:47 reviewer: **MUST-FIX**, one item (T0641-on-T0640.patch; read only, nothing compiled or run).

1. LOCKING of the directive MS is not looked at. cobaltite-ir files.rs:231-232 and 823 accept `LOCKING IS MANUAL | AUTOMATIC` in SELECT and OPEN for a relative or indexed file, as "the locks do nothing". one_path.rs:7 says that the lock clauses are refused before a run, which is true for LOCK MODE, SHARING and OPEN WITH LOCK, not for these. HRLHLHDMSO01U913: MANUAL allows several locks on the file, AUTOMATIC locks the current record, and AUTOMATIC is the default of relative and indexed files with MS. So the file is not exclusive.
   It fails for: `$SET MS"2"`, two indexed files on one path, both OPEN I-O (with LOCKING IS MANUAL, or with no clause): 9/065 now, 00 before, and no page gives 9/065 there. Refuse it at the OPEN as for AUTOLOCK (record locks are not done here), or make it a point; keep 9/065 for sequential files and for LOCKING IS EXCLUSIVE / NO LOCKING (HRLHLHDMSO01U914). OUTPUT stays as the table has it. Rust, native and Java, with a test for the clause, for the default and for EXCLUSIVE; correct the comments in one_path.rs and files.rs, and execution.md (en/zh/ja).

NICE:
- An OPTIONAL file which is not there, opened I-O or EXTEND (status 05), is not held (connection.rs `open_at`, `is_missing`; Java `isNotThere`), also not once its first WRITE has made it. A second file can then open the path for OUTPUT with 00. Hold it when it is created, or name the gap in execution.md: "a missing OPTIONAL file has nothing open" is right only for INPUT.

Checked and right, by reading:
- Status: BKFHFHSHAFS012 and fhshaf of Net Express 3.0, Server Express 1.0 and 2.0: 9/065 by OPEN. Same run unit: lrcpro of Net Express 3.0 and Server Express 1.0, HRLHLHCPRO01U019. Default sharing: BKFHFHSHAFS002. Table: HRLHLHPDFA07 agrees with `is_normal`.
- Levels: KB 14631 says that Object COBOL Developer Suite did not see two OPENs of one file and Server Express does. mgrunt of 4.0 SP2: same_proc_excl_detection is ignored while intra_process_record_locking is TRUE, the default. mgrunt of 2.0 has the same newer tunable. FALSE, and OPENINPUTSHARED other than OFF, are refused.
- INPUT twice stays 00, also INPUT with a reader of another program. LOCK MODE, SHARING and OPEN WITH LOCK of Micro Focus were refused before this change too, so no valid program with them changes (gnucobol.rs:2255-2268 tests LOCK MODE and WITH LOCK).
- CLOSE and CANCEL free the path (`Held` is dropped with `Open`), SORT USING/GIVING, EXTERNAL (41), links, relative paths. UFI024 is tested at the default, `measured` and `unguaranteed`.
- Counts 375 and 598 agree with the registry and the inventory. SHA256SUMS: all new lines match the files in the main checkout. No `fn` twice in the test files. No compile error found by reading; that is no proof.
- 2026-12-26 09:12 pm: 1 MUST-FIX each sent back. UFI025 is dropped: a READ waits, with a warning; COBALTITE_PIPE_WAIT ends it only when set.
- 2026-12-26 09:30 pm: fixes written (review2 patch); sent for re-review.

2026-12-26 08:56 reviewer, second review (T0640-T0641-review2.patch; read only, nothing compiled or run): **PASS**.

- LOCKING with MS: the OPEN is refused only when another file of the run unit has the path open and the table lets both have it; one file alone, INPUT twice, OUTPUT, EXTEND of keyed files, EXCLUSIVE, NO LOCKING and sequential files are as they should be. LOCKING of the OPEN takes the place of that of the SELECT. Interpreter, native (`cbl_open` has the new argument in the declaration, the call and the function) and Java are equal, each with tests.
- Correction of my NICE of 08:47: for Micro Focus, I-O and EXTEND make the missing OPTIONAL file at the OPEN (`Uncreated` is of GnuCOBOL only), so it was held already. The new tests and the new sentence in the docs are right.
- NICE: externals.rs:72 now also refuses an EXTERNAL file whose programs differ in MS or LOCKING, before it is opened and also with no second file on the path. Such programs ran before. It follows AUTOLOCK, but has no test for MS or LOCKING, and execution.md does not say it. Add both, or let an EXTERNAL file differ there.
- INPUT twice with LOCKING IS EXCLUSIVE gives 00. No page settles it, so it needs its own task, not this batch. Against 00: LOCK MODE IS EXCLUSIVE shares with NO OTHER whatever the mode (BKFHFHSHAFS002; HRLHLHPDFA07: a successful OPEN locks the file exclusively), which would give 9/065. But the pages of MS (HRLHLHDMSO01U913, HRLHLHDMSO01U914) say only "exclusive lock", do not say that this is LOCK MODE IS EXCLUSIVE, and make it the default of sequential files. Read that way, every second INPUT of a sequential file with MS would get 9/065. The task: search the older pages of LOCKING, then the status or a point, for the clause written out and for the default. The same for INPUT with EXCLUSIVE beside a file with record locks.
- 2026-12-26 09:42 pm: re-review: T0641 PASS, T0640 one docs line; EXTERNAL difference to be allowed as before. Then ready for the EC2 round.
- 2026-12-26 09:50 pm: review3 patch written; sent for a last look. EC2 start asked of the user, not approved yet.

2026-12-26 09:03 reviewer, last look (T0640-T0641-review3.patch; read only, nothing compiled or run): **PASS**.

- `is_locked` and `isLockedAt` decide alike: 9/065 if it is so by every description, UFI024 for the old levels, the new refusal only if the descriptions which count give different results, else the refusal for record locks. With one description this is the rule passed before.
- Native: the list of an EXTERNAL file starts empty, and an empty list would give 9/065 always. It is never empty at an OPEN: `load` adds that of each program at its first start, the first program included (lib.rs:362), and CICS levels and CANCEL make only files anew which are not EXTERNAL. Metadata version 33 is right.
- CANCEL: a program which was called still counts after it, in all three. A program inside another one counts in Java only when it runs, as in the others.
- An open file keeps the descriptions of the programs called before its OPEN; one called later does not count for it, in all three. No test has this order (OPEN, CALL, OPEN of the other): NICE, not needed for this batch.
- Tests: interpreter (three pairs of settings), Java against the interpreter, native one-path-external-mf. The three languages agree. The line of UFI024 in the inventory is right.
- 2026-12-26 09:54 pm: last look PASS; ready for the EC2 round, waiting for the approval of the user.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
