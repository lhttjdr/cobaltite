# Settled by the threads read later (T1222, 2026-12-30)

One line for each point: code, what holds, what has to change. Evidence and quotations are in the file of the area. Addresses: https://community.rocketsoftware.com/ and the path given.

| Code | What holds | Evidence | What has to change |
| --- | --- | --- | --- |
| UCA037 (calls) | A CALL with a literal **is** checked against a program prototype of that name, as against a call prototype; one which fits runs | rocket-visual-cobol-28/help-using-program-prototypes-27962, 2026-03-26, Visual COBOL (version not told), ISO2002, sources and both messages shown | Registry: retire the point; `unguaranteed` = `unchecked` is wrong. Rule: a CALL which fits runs; one which does not goes to UCA030. Docs: `docs/evidence/README.md#mf-prototypes`, compatibility and design rows which say that no page tells it. Before that: no page says otherwise (HRLHLHPDF804 names EXTERNAL only) |
| URR048 (run) | `intra_process_record_locking=FALSE`, **UNIX**: files of one process do not lock each other: a READ of a record which the same process has locked gives 00, OPEN OUTPUT beside an open INPUT succeeds; other processes are locked as always | rocket-net-express-server-express-30/: record-lock-status-returned-unexpectually-9-068-14653 (KB 4543), record-locking-enforced-within-a-process-in-server-express-but-not-in-ocds-21346 (KB 7229), file-status-9-065-opening-output-file-23002 (KB 14631, Server Express 5.1): statements of the vendor, no listing | Registry: narrow to Windows, where the page (HRRTRHRTCF0S) leaves it to the operating system. Value for UNIX: taken. Docs: `execution.md` 1428 and 1699, `docs/evidence/README.md` 1355. What two such files see of each other's writes stays UFI024 |

Confirmed, not a point: **H1 (T1199)**, user function keys are off at first in Visual COBOL on Windows (rocket-visual-cobol-28/function-keys-not-recognised-10546, 2019-07-13 to 16).

Tests:
- `call_literal_is_checked_against_a_program_prototype` (27962, HRLHLHPDF804): the two CALLs of p0.cbl, without ISO2002, which ours refuses for other reasons.
- `intra_process_record_locking_false_on_unix` (KB 7229, HRRTRHRTCF0S): READ WITH LOCK by two SELECTs of one file: 00 with FALSE, 9/068 with TRUE; a second run: 9/068 with both.
- `perform_type_osvs_falls_through` (RC 4327, HRCDRHCDIR53): the program of the thread, both outputs; holds today with run.
