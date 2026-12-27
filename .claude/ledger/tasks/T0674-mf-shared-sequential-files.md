---
id: T0674
title: Micro Focus - shared record sequential and line sequential files (split piece 5)
state: running
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
depends: [T0672]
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

- 2026-12-27 14:01 → … runtime-engineer (plan, code first)

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.

## Notes

- 2026-12-26 runtime-engineer (from the third review of T0667): MS with `LOCKING IS EXCLUSIVE` on a sequential file counts as no clause between runs, so two runs both get 00 in silence.
- Sequential files without a clause and without RM, or with AUTOLOCK, are not kept apart from each other either (Table 14-3: 9/065 for two without a clause unless both are INPUT). The docs say "not yet".
