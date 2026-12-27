---
id: T0836
title: Micro Focus - file status for a full disk: 9/007 or 34, by version and organization
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 34
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: []
commits: [684034918]
---

## Brief

We give 34. The example in fhfsta (Server Express 2.0) shows 9/007 "disk space exhausted"; 34 is there for "externally defined boundaries" only. Find for each version (1.x to 12.0, Server Express, Net Express, Object COBOL, Visual COBOL, Personal COBOL) what the tables of file status say of a full disk, for sequential, line sequential, relative and indexed files, at WRITE, REWRITE and CLOSE; also run-time messages 007 and 034, status mappings (ANS85, MF, IBMCOMP, Host File Handler) and RM/ENTCOBOL conversions. First the conclusion with page IDs, then who changes what in the code.

## Time

- 2026-12-27 14:02 → 14:13 manual-researcher (research)
- 2026-12-27 14:16 → 14:52 runtime-engineer (code, tests, docs; together with T0837, half counted here)
- 2026-12-27 15:11 → 15:17 runtime-engineer (corrections after the review, T0836, T0837 and T0674 together; counted in T0837)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 5 min counted here)

## Log

- 2026-12-27 14:01 pm: created from the report of T0834.
- 2026-12-27 14:02 manual-researcher: started.
- 2026-12-27 14:13 manual-researcher: research done. Patch C:/Users/lhttjdr/.cobaltite/patches/T0836.patch on 22a6a37f7 (docs/evidence/micro-focus.md en, zh, ja, reference/README.md, SHA256SUMS), not committed; only git apply --check was run. 29 pages in reference/micro-focus/t0836, copied to S3. The code is not changed.

- 2026-12-27 14:16 runtime-engineer: code started, on top of T0834.
- 2026-12-27 15:07: written. needs EC2: on tree 7faa4be7 (all of T0834 to T0837) the rest of the runs, `cargo test --locked -p cobaltite-java` from `mf_record_locks` on, `-p cobaltite-llvm`, `-p cobaltite-native`. Green on it: check of the workspace, cobaltite-runtime, -rules, -semantics, -ir, -interp, cobaltite-cli two_runs 38, unit_test 12, compile 29, json 24, manual_pages 3, cobaltite-java before `mf_record_locks`. The box is stopped since about 15:01. Nothing committed. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0834-T0837.patch.
- For existing programs: a Micro Focus program that asks for 34 at a full disk gets 9/007 now. Other dialects keep their value.
- 2026-12-27 15:17: corrected after the review, not compiled, needs EC2. Runs for 1 and 2 (the earlier green runs were on tree 7faa4be7, before these corrections): `check --locked --workspace --tests`; cobaltite-runtime; -rules manual_pages; -java; -llvm; -native; cobaltite-interp; cobaltite-cli two_runs, unit_test, compile, json.
- NOANS85: no program with it runs, run, compile and java refuse the directive itself (options.rs, ANS74, HRCDRHCDIR18). So 9/007 with it cannot be tested; `no_program_with_noans85_runs_bkfhfhfstas008_hrcdrhcdir18` pins the refusal in the three ways instead, execution.md says it, and the comment of DISK_FULL no longer claims it.
- README (en/zh/ja) names the versions whose pages have 9/007; it is taken over for the others. execution.md: only WRITE is the example of the pages, the other statements are our reading.
- Series of patches: log of T0835.
- 2026-12-27 15:34: its patch is saved again for T0837 (tree dca3805f); nothing of this task changed.
- 2026-12-27 15:39: patch series saved again, trees in the log of T0835; nothing of this task changed.
- 2026-12-27 17:04: committed in 684034918; tests in the log of T0835.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

A full disk is 9/007 in Micro Focus, not 34.

- Pages: "this COBOL system returns an extended file status of 9/007 ... meaning "disk full"": system-reference-2-62 (MPE/iX), fhstat and fhscod (Object COBOL 4.1), fhfsta (Net Express 3.0/3.1, Server Express 1.0, 2.0, 4.0 SP2, REUZE 6.0d), BKFHFHFSTAS008 (Visual COBOL 2.3 Update 2 to 11.0), hfq1742952287070 (11.0 and 12.0). No version says otherwise; the copies here of Net Express 4.0 to 5.1 and Server Express 2.2 and 5.0 to 6.0 are silent.
- ANS85 and NOANS85 alike: the extended code is returned if it is more specific.
- Organization and statement: no page makes a difference. The example is WRITE; the status item is set after REWRITE and CLOSE too. So 9/007 for all four organizations at WRITE, REWRITE, DELETE and CLOSE is a reading of the general rule, not a sentence of a page.
- Without FILE STATUS: COBRT007 (HRERRHRERR09, rjv1742951691955), the run ends.
- 34 (sequential) and 24 (relative, indexed) stay for "externally defined boundaries" (HRFLRHFSTA01). RT194 "File size too large" stands beside 34 in fhscod of Object COBOL 4.1.
- Conversions: msstat gives 24/34 (HRFLRHFSTA03); the tables of rmstat have no row for 9/007; hoststat has no table. CONVERTSTATUS is refused here already.

Code to change, for the Micro Focus dialects only (runtime-engineer; written, see Log):

- crates/cobaltite-runtime/src/files.rs:1253 (`status`, which does not know the dialect), keyed.rs:1093; constant beside BROKEN_PIPE and FILE_LOCKED, files.rs:88.
- crates/cobaltite-java/src/CobolFile.java:1480 and 1487 in branch r284-locks, and its text of a failed status (9/042, 9/065, 9/068) needs 9/007.
- The tests and docs of T0834 pin 34 for MF and cite HRLHLHPDFC0E: its patch must be corrected before it is merged.
- INVALID KEY does not take 9/007 (status key 1 is 9), a USE procedure does.

Tests: /dev/full in the three ways, WRITE and CLOSE, MF:19 (BKFHFHFSTAS008) and the newest version (hfq1742952287070), with NOANS85 too, and without FILE STATUS the message 007 (HRERRHRERR09). GC keeps its own value.

### Review

2026-12-27 cobol-reviewer, T0834-T0837.patch on 1f20366b7, by reading only: **RETURNED**, small. The code is right: 9/007 only for files with the Micro Focus mapping, 34 kept for all others, in Rust and Java; no other 34 is left in the runtimes.

1. NOANS85 has no test. The evidence page (three languages) and the comment of DISK_FULL (files.rs) say that it is the same as ANS85; the Result asked for the test. Add it to a_sequential_file_on_a_full_disk_....
2. "in every version" (docs/dialects/compatibility/README.md, the new item, zh, ja) is more than the pages carry: the evidence page itself names COBOL 3.2 and 4.0.5, Personal COBOL 1.1, Net Express 4.0 to 5.1, Server Express 2.2 SP1 and 5.0 to 6.0 as silent. Say that it is taken over for those.

File kinds: carried. fhfsta names none, and system-reference-2-63 says that a code holds for any organization unless specified otherwise. Statements: only WRITE is the example; execution.md states "each statement which writes" as if the page said it. The evidence page tells it rightly; half a sentence in execution.md would do.

### Second review

2026-12-27 15:18 cobol-reviewer, T0834-T0836-T0837.patch after T0835.patch, what changed, by reading only: **PASS** once it compiles and the tests pass.

- NOANS85: right. The directive is refused before anything runs, the test drives run, compile and java to it, and execution.md says so.
- The versions whose pages have 9/007 are named, the others are told as taken over; the statements other than WRITE are told as our reading. en, zh and ja agree.

## Notes for others

- T0837, WRITETHRU: ON "Ensure that all modifications are flushed to disk before the completion of each operation that updates the file", OFF is the default (fhcnfg, Server Express 2.0; HRFLRHEXFH26; yza1742952086742 of 12.0). So WRITE, REWRITE and DELETE tell of the full disk themselves, with 9/007.
- T0837, directive WRITETHROUGH/WRITETHRU: "every write operation goes to the disk file straight away"; needs CALLFH, default NOWRITETHROUGH, by $SET around a SELECT for single files (HRCDRHCDIR7D; deo1742953124871 of 12.0). No page names a status with either. docs/dialects/compatibility/option-effects.md:842 says that only a crash shows it, which is not so on a full disk.
- 2026-12-27 14:13 pm: research done; the code goes to the runtime-engineer with T0834 and T0837.
