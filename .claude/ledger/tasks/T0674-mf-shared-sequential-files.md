---
id: T0674
title: Micro Focus - shared record sequential and line sequential files (split piece 5)
state: planned
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
depends: [T0672]
---

## Brief

Piece 5 of section 7: I-O locks, several EXTEND, sequential files with AUTOLOCK.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.

## Notes

- 2026-12-26 runtime-engineer (from the third review of T0667): MS with `LOCKING IS EXCLUSIVE` on a sequential file counts as no clause between runs, so two runs both get 00 in silence.
- Sequential files without a clause and without RM, or with AUTOLOCK, are not kept apart from each other either (Table 14-3: 9/065 for two without a clause unless both are INPUT). The docs say "not yet".
