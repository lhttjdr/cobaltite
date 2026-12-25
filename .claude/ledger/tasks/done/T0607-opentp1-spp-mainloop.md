---
id: T0607
title: "OpenTP1: SPP service programs and MAINLOOP"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 53
commits: 50d22ca86, de235a1e8
progress: 100
started: 2026-12-26 02:42
updated: 2026-12-26 04:25
state: merged
worktree: ../koopa-rs-t0607-opentp1-spp
branch: t0607-opentp1-spp
depends: T0589
claims: crates/cobaltite-description/src/opentp1.rs, cobaltite-interp/src/opentp1.rs and its frame hook, cobaltite-rules/unspecified/opentp1.toml (UTP006 on), cli tests/opentp1.rs, docs using/input/README.md#opentp1
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-26 02:42 → 03:23 runtime-engineer (41 min)
- 2026-12-26 03:28 → 03:34 runtime-engineer (6 min, review fixes)
- 2026-12-26 04:19 → 04:25 runtime-engineer (6 min, tests on EC2, commit)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-26 02:42 runtime-engineer: started; reading T0589 and the pages.
- 2026-12-26 03:23 runtime-engineer: committed 50d22ca86. EC2: check --workspace --tests 0 warnings; cli opentp1 24/24 (compiled test not skipped); description 77/77; java descriptions 4/4, unspecified 2/2; rules manual_pages 3/3, unspecified 21/21, docs_contents 3/3; cli unspecified 11/11; interp all 49 binaries ok, run before the last small edit of interp/src/opentp1.rs (the [mq] check moved to the description), after which it was only built and opentp1 rerun. No golden or NIST run.
- 2026-12-26 03:23 runtime-engineer: found on the way: a service program which uses ADDRESS OF its parameters failed ("the address of L-IN"); fixed in interp/src/pointers.rs, tested.
- 2026-12-26 03:23 runtime-engineer: choices to check in the review: RPC without an answer is executed at the CALL; the main program of another service group is not executed; MAINLOOP comes back after the last request of the description; one process a group (DEFI0133), refused beyond; a length above the client's gives 00309 (PCBL0114), a write beyond is UTP009.
- 2026-12-26 03:34 runtime-engineer: blocked, needs EC2. The 7 review items and the doubts are written, uncommitted on 50d22ca86, neither compiled nor tested.
  1. An OPEN (also USING/GIVING of SORT) of a file which another process of the run has open is refused unless both only read (interp files.rs `not_open_elsewhere`, `files_of_others`). Test processes_do_not_share_an_open_file_pcbl0114 (indexed file; client, idle group, waiting client, second group, SORT).
  2. "OpenTP1: the process of the service group G starts without its main program: ..." once a process, tested in service_groups_are_processes_of_their_own_...
  3. EXEC SQL, CICS, DLI, communication with a program of another group, and in-transaction with EXEC SQL, refused before the start (`refused_service`); the refusals at the CALL are gone. Test service_programs_refused_before_the_run_pcbl0114.
  4. C = 1 and 33 ignore data name I; tests with I = 0 and 2000000.
  5. The branches of a chained RPC are counted together (`Occupied::continues`). Also found: a CALL with C = 0 which ends a chained RPC made outside the transaction was not counted as a branch; fixed. Both in one_process_for_a_service_group_...
  6. Abnormal end of a service in the input README and the evidence, en/zh/ja; test of a failing service also with C = 1.
  7. Totals: 580 rows, 90 by tasks, classes 50/7/523, the UTP row 11.
  Doubts: text of WAIT, text for RPC without an answer to a group in use, CBLDCRSV after a failed OPEN (UTP001), module comment.
- 2026-12-26 03:34 runtime-engineer: tests to run on EC2 (ec2.sh t0607-opentp1-spp), then commit:
  - cargo check --locked --workspace --tests (0 warnings)
  - -p cobaltite-cli --test opentp1 (26 expected; compiled test with --nocapture, not skipped), --test unspecified
  - -p cobaltite-interp (whole crate: files.rs, sorting.rs and the machine changed; not rerun since before 50d22ca86's last edit)
  - -p cobaltite-description
  - -p cobaltite-rules --test manual_pages --test unspecified --test docs_contents
  - -p cobaltite-java --test descriptions --test unspecified (no registry change since 50d22ca86)
  - delete target/tmp afterwards
- 2026-12-26 03:35 runtime-engineer: the two nits of the re-review fixed in interp files.rs (open_device forgets the path; comment of UNLOCK), uncommitted, not compiled; still needs EC2.
- 2026-12-26 04:25 runtime-engineer: review fixes compiled and passed at the first run, committed de235a1e8. EC2: check --workspace --tests 0 warnings; cli opentp1 26/26 (no Skipped), unspecified 11/11; description 77/77; rules manual_pages 3, unspecified 21, docs_contents 3; java descriptions 4, unspecified 2; interp 1264 passed, 6 ignored, 49 of 49 results. Golden and NIST not run (batch). target/tmp removed. The fixes touch interp files.rs, sorting.rs and lib.rs, which are not in the claims.

## Result

- Review fixes (de235a1e8): a file open in another process of the run is refused unless both only read; services with EXEC SQL, CICS, DLI or communication are refused before the start; branches of a chained RPC are counted together.
- `program` of [[opentp1.services]]: CBLDCRPC('CALL    ') executes the service program, in a process of its group with own storage and files; answer, length and status go back as PCBL0030 and PCBL0114 say; branch of the client's transaction with the rollback rules of T0589; locks of the whole transaction.
- CBLDCRSV('MAINLOOP') executes [[opentp1.requests]] (PCBL0129).
- Points UTP006 to UTP011, refused at every level, tested at default, unguaranteed and measured. Java and compiled programs refuse before the start, tested with `program` and `requests`.
- Docs en/zh/ja: input README, compatibility row, unspecified-behaviour (357 points, 580 rows), evidence. The CALL in a rollback-only transaction is stated as our reading.

## Notes for others
- 2026-12-26 03:34 runtime-engineer: left after the review: real sharing of an open file between the processes of a run (record locks, writes seen by the other) is refused, not done; it needs the indexed and relative files of cobaltite-runtime to be written through instead of at CLOSE. A task of its own if it is wanted. RPC without an answer to a group in use is refused, as no request is queued.
- 2026-12-26 03:23 runtime-engineer: not done, refused with a message: service programs called by CBLDCRPC in a run with EXEC SQL, CICS, DLI, the communication module or [mq] (each process would need its own); in-transaction requests with EXEC SQL; more than one process a group; the main program of a called SPP; Java and native.
- 2026-12-26 03:23 runtime-engineer: crates/cobaltite-description/src/lib.rs (5 lines, not in the claims; no running task claims it) refuses [mq] with such a program.
- 2026-12-26 03:23 runtime-engineer: reference/hitachi/3000-3-d52-e0.pdf is in the main checkout (git-ignored); its README row and SHA256SUMS line are in the commit.
- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 02:07 pm: from T0589's review: a CALL in a transaction that is already rollback-only gives 00000 in run; PCBL0114 says nothing about it. State it as our reading in docs/using/input/README.md (en/zh/ja) while working on this.
- 2026-12-26 02:08 pm: 3000-3-D52-E0 (Jan 2026) is newer than D52-D0 in reference/; if this task cites the system definition, fetch E0 first (T0618 Open: defaults left out in DEFI0133, name characters in DEFI0138).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0607-opentp1-spp); estimate now 1.5 h.
- 2026-12-26 03:24 pm: 50d22ca86 verified; review dispatched.

## Review

- 2026-12-26 03:28 rules-reviewer: 50d22ca86 MUST-FIX (7).
  1. Lost updates in shared files, status 00 (crates/cobaltite-interp/src/opentp1.rs:259-271; crates/cobaltite-runtime/src/keyed.rs:3, 212-214, 728-738): an indexed file is in memory while open and rewritten whole at CLOSE; client and service process have their own copy, the later close overwrites (close_servers after close_all). Sequential output is buffered; UNLOCK assumes one run unit (files.rs:231). Share the file properly, or refuse an OPEN of a path another process of the run has open unless both only read. The file test uses two different files.
  2. The main program of a called SPP is skipped silently (docs only). PCBL0029 lets it initialise the process: write a line to the messages of the run when a group's process starts, with a test.
  3. Refusals after something has run: interp opentp1.rs:288-290 (in-transaction request with EXEC SQL refused only at its turn); :245-247 (EXEC SQL, CICS, DLI, communication module with a program of another group, refused at the CALL; the test pins "BEFORE"). Decide them before the start, as [mq] (e.g. refused_service).
  4. C = 1 (and 33) with I < 1 gives 00301 (description opentp1.rs:843; I > 1 MB at 846); PCBL0114 (1): the answer length is ignored without an answer. Test I = 0.
  5. Child branches of a chained RPC forgotten (description opentp1.rs:497, children = 0 at each service): BEGIN; CALL G C=4 (G calls H); CALL G C=0 (G calls H); CALL G. One branch (PROG0062 (4)) with two children: PROG0063 (6)/(7) keeps the process; the run executes the last CALL. Reset only when a new branch starts.
  6. Abnormal end of a service missing in docs/using/input/README.md and the search record: PCBL0114 (3), (7): 00307, 00314 with unlimited watch_time, 00378 with rpc_extend_function, nothing for C = 1; the run stops with the failure's position. State it; cite PCBL0114 (3) at UTP006/UTP009 in docs/evidence/README.md and why it does not settle them. en/zh/ja.
  7. Stale totals docs/unspecified-behaviour.md:998-999 (zh 997-998, ja 998-999): TSV has 580 rows, 50/7/523.
  Neither RPC without an answer nor MAINLOOP's return needs a point code. Doubts: WAIT refusal wording for C = 1 (description opentp1.rs:1038); reason text for C = 1 to a busy group; CBLDCRSV after a failed OPEN untested; module comment line 18 not rewrapped.
- 2026-12-26 03:28 pm: sent back; code first, no box.
- 2026-12-26 03:34 pm: re-review of the uncommitted fixes dispatched. Sharing of open files -> T0628.
- 2026-12-26 03:35 rules-reviewer: uncommitted fixes on 50d22ca86 PASS, subject to the EC2 tests and the commit. Two nits sent to the author: open_device (crates/cobaltite-interp/src/files.rs:356) should clear opened_at; the comment at files.rs:254 holds only for processes of this run.
- 2026-12-26 03:36 pm: both nits verified in the uncommitted tree (files.rs). Ready for the EC2 round of batch 279.
- 2026-12-26 04:25 pm: de235a1e8 verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
