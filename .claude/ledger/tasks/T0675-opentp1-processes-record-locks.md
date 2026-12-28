---
id: T0675
title: Micro Focus - OpenTP1 processes on the same store and record locks (split piece 6)
short: OpenTP1 多进程记录锁
state: ready-to-merge
worktree: ../koopa-rs-t0670-opentp1-two-runs
branch: t0670-opentp1-two-runs
priority: high
owner: runtime-engineer
size: M
estimate_h: 0.6
progress: 100
actual_min: 38
finished: 2026-12-29 01:59
commits: [a0798ed80, 8b4722a43, e44882aa6]
started: 2026-12-29 00:51
updated: 2026-12-29 01:59
claims: [cobaltite-interp files.rs and opentp1.rs, cobaltite-runtime one_path.rs, record_locks.rs, connection.rs, opentp1.rs of cobaltite-cli/tests]
depends: [T0672, T0844]
---

## Brief

Piece 6 of section 7: AUTOLOCK and others between client and SPP.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-29 00:51 → 2026-12-29 01:24 runtime-engineer (33 min)
- 2026-12-29 01:34 → 2026-12-29 01:48 runtime-engineer (return, together with T0670: 5 of 14 min)

## Cases

Client and SPP are two run units (PCBL0114, (9)) which share one store (thread-local lists of one_path.rs, keyed.rs). Which statement locks, frees or gets 9/068 is settled (done/T0666, sections 1 to 4), the same between run units (CPRO, BKFHFHSHAFS002). Today every OPEN which needs record locks is refused between processes.

| # | Case (relative, indexed, record sequential each) | Expected |
| --- | --- | --- |
| 1 | AUTOLOCK, FILESHARE, LOCK MODE AUTOMATIC / MANUAL, MS, SHARING ALL with LOCK MODE: both I-O | both 00 (PDFA07, PDF611) |
| 2 | client READ locks, SPP READ / REWRITE / DELETE of that record; and the other way round | 9/068 (S010, S012, PDFB07, PDF80B); another record 00 |
| 3 | SPP adds or changes a record, client reads it | sees it at once; both in the file after the last CLOSE |
| 4 | the lock stays after EXIT PROGRAM of the service, until its next I/O, UNLOCK, COMMIT, CLOSE | 9/068 until then (S008, S011) |
| 5 | COMMIT / ROLLBACK statement in one process | frees its own locks only (PDF808, PDFB06: files of the run unit) |
| 6 | UNLOCK in one process | does not free or doubt the lock of the other (PDFC0A: of the run unit); no UFI036. Inside one process UFI036 as today |
| 7 | READ WITH WAIT, RETRYLOCK on a record of the other process | refused at the READ: that process goes on only when this one gives back control (T0666, 6.14); own text |
| 8 | OUTPUT, EXTEND of a keyed file, one without the clause | 9/065 as today |
| 9 | the two do not describe the file alike; UFI033 (SHARING without LOCK MODE), UFI035 | refused / asked, the text names the other process |
| 10 | SORT USING or GIVING beside such a file | refused, 9/065 where the modes tell it, as today |
| 11 | levels with UFI024, GnuCOBOL and the other dialects | refused as today |
| 12 | INPUT and INPUT; modes alone (9/065); one after the other | as today |
| 13 | two service groups; a second cobaltite run beside both | each a run unit; the run has its locks as one |
| 14 | end of the run with files left open in the SPP | written, locks gone |

compile and Java refuse `[opentp1]`: does not apply. No program of today stops.

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-29 00:51 runtime-engineer: case table stands. keyed.rs is T0859's: not touched; its texts "of the same run unit" are put right in the interpreter.
- 2026-12-29 01:24 runtime-engineer: precheck of 8b4722a43 against 7d931e747: ok (commit, text, check, clippy, rules, tests); opentp1 90, description 85, runtime 210, interp lib 2, rules 31, 0 failed. On d948c2dce, not on the final 8b4722a43: two_runs 80; the interp binaries mf_record_locks, mf_one_path, micro_focus_conventions, described: 13, 27, 41, 27 passed (the output does not say which is which), 0 failed. Not run: whole workspace, golden full, NIST, Java, Windows.
- 2026-12-29 01:30 rules-reviewer: RETURN, first review of a0798ed80 (read only, nothing run): UFI037 between processes is no case and its message still names the run unit; the guide says that the next I/O frees a lock, which is wrong for files which lock several records; EXTEND, line sequential, UFI028 and multiple locks between processes are possible now and have no case. By reading, every test of the locks fails without the fix, at the second OPEN.
- 2026-12-29 01:59 runtime-engineer: all 4 points of Review 1 corrected in e44882aa6 (Answers below). precheck of e44882aa6 against 7d931e747: ok (commit, text, check, clippy, rules, tests); opentp1 98, description 85, interp lib 2, runtime 210, rules 31, 0 failed. Also on e44882aa6: two_runs 80, mf_record_locks 41, mf_one_path 27, micro_focus_conventions 27, described 13, 0 failed. Not run: whole workspace, golden full, NIST, Java, Windows. The new tests against 385ff539e, before the fix: 9 of 12 fail, among them every test of the locks between processes.
- 2026-12-29 02:01 rules-reviewer: PASS, second review of e44882aa6 (read only, nothing run): all 4 points dealt with, UFI037 names the process at the default and gives 9/068 at unguaranteed. May follow: is_locked_elsewhere is not reset when the lock is one of another run, so UFI037 can then name a process of this run (keyed.rs:1936, interp files.rs:206).

## Result

- Client and service groups have a file open together where one run unit could, with record locks; each process is a run unit of its own (`enter_run_unit`), so UNLOCK, COMMIT and ROLLBACK leave the locks of others and UFI036 is not asked between them.
- Refused: a READ which would wait for another process; SORT USING; versions without locks inside a run unit.
- Cases: design/cases/mf-record-locks-between-processes.tsv (30), each with a test.
- keyed.rs (T0859) not touched: its texts name "another file of the same run unit", which `refuse_change` of the interpreter replaces. Once T0859 is merged the text can come from keyed.rs itself.

## Review 1 (RETURN, a0798ed80)

1. UFI037 between processes: no case, and the message (record_locks.rs:114, from files.rs:512) says "another file of the run unit has locked"; it does not go through `refuse_change`. Relative file, LOCK MODE AUTOMATIC, client has record 1, the SPP does READ NEXT with another number in RELATIVE KEY. Row, test at the default and at `unguaranteed`, the point in design/opentp1-files.md.
2. docs/using/input/README.md:528 (ja, zh :481) "goes with the next I/O of its own process": not with LOCK ON MULTIPLE RECORDS, ROLLBACK, MS MANUAL, and START never frees one. RLP006 the same. No case has multiple locks or WRITELOCK between processes.
3. Refused on main, run now, without a case: AUTOLOCK with EXTEND and EXTEND, EXTEND and INPUT of a sequential file; line sequential I-O and I-O; UFI028 (client reads without a lock, SPP deletes, client REWRITEs); EXTEND of a keyed file; one side without the clause (9/065).
4. Comments out of date: opentp1.rs:939 (test), connection.rs:478.
Run the tests once against the code before the fix and log it.

### Answers (e44882aa6)

1. The message of UFI037 names the other process (`told_of_lock` in files.rs, used by `refuse_change` too). Test: the_number_of_a_record_locked_by_another_process_ufi037, at the default and at `unguaranteed`; it fails on 8b4722a43. The point is in design/opentp1-files.md.
2. Guide (en, zh, ja) and RLP006 corrected. Test: how_long_a_process_keeps_its_locks (LOCK ON MULTIPLE RECORDS with COMMIT, UNLOCK and CLOSE; WRITELOCK; START). ROLLBACK is in record_locks_between_processes (RLP007).
3. Tests: which_files_processes_have_together, a_record_deleted_by_another_process_ufi028.
4. Both comments corrected.
Against the code before the fix (385ff539e): all tests of the locks between processes fail there (9 of the 12 selected; the 3 others do not test this fix).
