---
id: T0674
title: Micro Focus - shared record sequential and line sequential files (split piece 5)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
depends: [T0672]
progress: 100
actual_min: 52
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
claims: [sequential files in the runtimes (one_path.rs, files.rs, CobolFile.java), unspecified/files.toml, their tests and docs]
commits: [13cdbc26f]
---

## Brief

Piece 5 of section 7: I-O locks, several EXTEND, sequential files with AUTOLOCK.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.


## Plan (runtime-engineer, 2026-12-27)

Pages (Server Express 2.0 English; same text as HRLHLHPDF611, 209, A07, B03 of Visual COBOL):
- lrpdf6 10.1.6.5.3 and Table 10-5: record sequential INPUT, I-O, EXTEND can be shareable; records are locked only I-O. AUTOLOCK: I-O locks one record, EXTEND "No lock".
- 10.1.6.5.4 and Table 10-6: line sequential files lock no record; AUTOLOCK shares INPUT, I-O and EXTEND; "Override in SELECT: No", so LOCK MODE is documentary there (209).
- lrpdfb: run units share an output file by EXTEND with AUTOMATIC or MANUAL, records in unspecified order; after 9/068 the position stays; who meets the end while another one has it EXTEND has to CLOSE (stays 10, then 46).
- Table 14-3: two without a clause 9/065 unless both INPUT.

In one run: both open where the table allows it, if both describe the records alike (else refused). Locks by the offset of the record in the table of the path: READ, REWRITE 9/068, UNLOCK, COMMIT, ROLLBACK, CLOSE as for relative files; UFI033, UFI035, UFI036 count too. EXTEND writes each record at once in one call; REWRITE makes the readers read anew.
Between runs: sequential files as relative ones by the table. EXTEND beside EXTEND or INPUT which share with all goes (also I-O of line sequential ones, which need no locks); I-O of record sequential ones that both could have stays refused.

Changes programs which run today: two runs with one sequential file without a clause, one of them writing, both had 00; the second has 9/065 now. With AUTOLOCK and I-O it is refused. Guide in three languages.

No new point: LOCK MODE of lines is settled by Table 10-6; LOCKING IS EXCLUSIVE of MS counts as the default (HRLHLHDMSO01U913: the default of sequential files is EXCLUSIVE), so 9/065 beside a writer. EXTEND SHARING READ ONLY beside INPUT ALL OTHER of another run stays refused.
## Time

- 2026-12-27 14:01 → 14:16 runtime-engineer (plan, code first)
- 2026-12-27 14:54 → 15:06 runtime-engineer (code first)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 25 min counted here)

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-27 15:07: code, tests and docs (en/zh/ja, guide) written, not compiled. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0674.patch (tree 42d00438 to 5783a191), on top of T0835, T0834-T0837 and T0843.
- needs EC2: `cargo check --locked --workspace --tests`; tests with --no-fail-fast of cobaltite-runtime, -rules (with manual_pages), -semantics, -ir, -interp, -java, -native, -llvm, and cobaltite-cli two_runs, compile, json.
- Not done: line references of UFI033, UFI035, UFI036 in docs/unspecified-inventory.tsv may be stale; check at the run.
- 2026-12-27 15:17: small points 1 to 3 of the review corrected (mark `.cobaltite-writes` left out of the check; SHARING in the guide; OUTPUT and EXTEND in execution.md, en/zh/ja), not compiled. Point 4 stays for a later task.
- The patch is now tree 8ae5802e to 3a4ec319; series in the log of T0835.
- 2026-12-27 15:34: the same change, now e988cc60 to b1b1b452.
- 2026-12-27 15:39: patch series saved again, trees in the log of T0835; nothing of this task changed.
- 2026-12-27 17:04: committed in 13cdbc26f; tests in the log of T0835. Line references of UFI024, 025, 028, 030, 033, 038 in docs/unspecified-inventory.tsv corrected.
- Defect found by two_runs on Windows and corrected: several runs which extend a new file with a header (RECORDING V) each wrote a header. Now one run makes the file and the others wait for its header. Test `a_file_which_another_run_made_meanwhile_hrlhlhpdfb03_hrlhlhpdfa07`; with `many_runs_extend_...` 3 more times on Windows, green.

## Notes

- 2026-12-26 runtime-engineer (from the third review of T0667): MS with `LOCKING IS EXCLUSIVE` on a sequential file counts as no clause between runs, so two runs both get 00 in silence.
- Sequential files without a clause and without RM, or with AUTOLOCK, are not kept apart from each other either (Table 14-3: 9/065 for two without a clause unless both are INPUT). The docs say "not yet".

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

What changes for existing programs:

- STOPS programs that run on main today: AUTOLOCK or a LOCK MODE clause with I-O of a record sequential file shared between runs is refused (exit 3).
- Two runs with one sequential file without a clause, one of them writing: the second gets 9/065 (both got 00).
- Several shared OPEN EXTEND of one file run (refused with a clause on main).
- A warning also for sequential files where the system gives no lock.

### Review (2026-12-27, cobol-reviewer, T0674.patch read only, nothing compiled or run)

PASS once compiled and tested. No wrong result found. Small points 1 to 3 before the batch.

Answers:

1. I-O of a shared record sequential file in two runs is not undetermined, only not done: Table 10-5 (lrpdf6) has AUTOLOCK I-O shared with a lock on one record. The refusal says so ("which are not done here"). As valid code is refused, it needs a task of its own (record locks between runs, relative and indexed files too). A single run is not hit: a second SELECT of the same run strengthens the lock it has.
2. `is_normal` agrees with each cell of the table in HRLHLHPDFA07, and the defaults with Tables 10-5 and 10-6 (I-O, OUTPUT, EXTEND exclusive, INPUT not; AUTOLOCK shares I-O of lines). In one run the same table counts. Between runs one cell is refused instead of 9/065: point 4.
3. `is_locked` and `take` come before the open in connection.rs and in CobolFile.java, so nothing is made, truncated or written before a refusal or 9/065.
4. run and compile are one code; Java has the same order, texts, marks, gate and lock rules.
5. No fixed times in the new tests; one can fail by chance: point 1.
6. The guide tells who is affected, the message and what to set in en, zh and ja, with a tested example; SHARING is missing: point 2.

Small points:

1. two_runs.rs, `many_runs_extend_one_sequential_file`: `names(&folder) == ["data"]` can fail by chance. `RunLock::drop` leaves the empty file if the last two let go at the same moment (its own comment). The listing run clears `-lock` and `-shared`, but not `data.cobaltite-writes`, as it makes no mark. Leave that name out of the check, or end with one more EXTEND.
2. docs/using/input/README.md (en/zh/ja), "Shared is a file with ...": SHARING is not named any more, though the old table had it. SHARING WITH ALL OTHER counts as shared (record sequential only), READ ONLY lets only readers in.
3. execution.md, "If only one of the runs has them, the status is 9/065. So it is with `OUTPUT` or `EXTEND`": EXTEND there holds only for relative and indexed files now; it contradicts the bullet on sequential files below it (en/zh/ja).
4. one_path.rs `take` and `isTakenFromRuns`: EXTEND or I-O SHARING WITH READ ONLY beside a run which extends with AUTOLOCK or LOCK MODE is refused with "both may have it open"; the table has 9/065. `is_for_readers` finds the lock free for sharing, as that writer has it shared. The mark `.cobaltite-writes` would tell it. Safe, and execution.md tells of such refusals in general; can be a later task.

Doubt, not confirmed: a reader beside a run which extends can meet a record half written where it crosses a page of the system (Linux makes the length of the file grow page by page). For lines it would be two records. "At once and whole" is certain between writers only.
