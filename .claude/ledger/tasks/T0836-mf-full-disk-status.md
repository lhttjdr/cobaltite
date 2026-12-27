---
id: T0836
title: Micro Focus - file status for a full disk: 9/007 or 34, by version and organization
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 14
progress: 50
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: []
commits: []
---

## Brief

We give 34. The example in fhfsta (Server Express 2.0) shows 9/007 "disk space exhausted"; 34 is there for "externally defined boundaries" only. Find for each version (1.x to 12.0, Server Express, Net Express, Object COBOL, Visual COBOL, Personal COBOL) what the tables of file status say of a full disk, for sequential, line sequential, relative and indexed files, at WRITE, REWRITE and CLOSE; also run-time messages 007 and 034, status mappings (ANS85, MF, IBMCOMP, Host File Handler) and RM/ENTCOBOL conversions. First the conclusion with page IDs, then who changes what in the code.

## Time

- 2026-12-27 14:02 → 14:13 manual-researcher (research)
- 2026-12-27 14:16 → runtime-engineer (code, tests, docs)

## Log

- 2026-12-27 14:01 pm: created from the report of T0834.
- 2026-12-27 14:02 manual-researcher: started.
- 2026-12-27 14:13 manual-researcher: research done. Patch C:/Users/lhttjdr/.cobaltite/patches/T0836.patch on 22a6a37f7 (docs/evidence/micro-focus.md en, zh, ja, reference/README.md, SHA256SUMS), not committed; only git apply --check was run. 29 pages in reference/micro-focus/t0836, copied to S3. The code is not changed.

- 2026-12-27 14:16 runtime-engineer: code started, on top of T0834.

## Result

A full disk is 9/007 in Micro Focus, not 34.

- Pages: "this COBOL system returns an extended file status of 9/007 ... meaning "disk full"": system-reference-2-62 (MPE/iX), fhstat and fhscod (Object COBOL 4.1), fhfsta (Net Express 3.0/3.1, Server Express 1.0, 2.0, 4.0 SP2, REUZE 6.0d), BKFHFHFSTAS008 (Visual COBOL 2.3 Update 2 to 11.0), hfq1742952287070 (11.0 and 12.0). No version says otherwise; the copies here of Net Express 4.0 to 5.1 and Server Express 2.2 and 5.0 to 6.0 are silent.
- ANS85 and NOANS85 alike: the extended code is returned if it is more specific.
- Organization and statement: no page makes a difference. The example is WRITE; the status item is set after REWRITE and CLOSE too. So 9/007 for all four organizations at WRITE, REWRITE, DELETE and CLOSE is a reading of the general rule, not a sentence of a page.
- Without FILE STATUS: COBRT007 (HRERRHRERR09, rjv1742951691955), the run ends.
- 34 (sequential) and 24 (relative, indexed) stay for "externally defined boundaries" (HRFLRHFSTA01). RT194 "File size too large" stands beside 34 in fhscod of Object COBOL 4.1.
- Conversions: msstat gives 24/34 (HRFLRHFSTA03); the tables of rmstat have no row for 9/007; hoststat has no table. CONVERTSTATUS is refused here already.

Code to change, for the Micro Focus dialects only (runtime-engineer; not done):

- crates/cobaltite-runtime/src/files.rs:1253 (`status`, which does not know the dialect), keyed.rs:1093; constant beside BROKEN_PIPE and FILE_LOCKED, files.rs:88.
- crates/cobaltite-java/src/CobolFile.java:1480 and 1487 in branch r284-locks, and its text of a failed status (9/042, 9/065, 9/068) needs 9/007.
- The tests and docs of T0834 pin 34 for MF and cite HRLHLHPDFC0E: its patch must be corrected before it is merged.
- INVALID KEY does not take 9/007 (status key 1 is 9), a USE procedure does.

Tests: /dev/full in the three ways, WRITE and CLOSE, MF:19 (BKFHFHFSTAS008) and the newest version (hfq1742952287070), with NOANS85 too, and without FILE STATUS the message 007 (HRERRHRERR09). GC keeps its own value.

## Notes for others

- T0837, WRITETHRU: ON "Ensure that all modifications are flushed to disk before the completion of each operation that updates the file", OFF is the default (fhcnfg, Server Express 2.0; HRFLRHEXFH26; yza1742952086742 of 12.0). So WRITE, REWRITE and DELETE tell of the full disk themselves, with 9/007.
- T0837, directive WRITETHROUGH/WRITETHRU: "every write operation goes to the disk file straight away"; needs CALLFH, default NOWRITETHROUGH, by $SET around a SELECT for single files (HRCDRHCDIR7D; deo1742953124871 of 12.0). No page names a status with either. docs/dialects/compatibility/option-effects.md:842 says that only a crash shows it, which is not so on a full disk.
- 2026-12-27 14:13 pm: research done; the code goes to the runtime-engineer with T0834 and T0837.
