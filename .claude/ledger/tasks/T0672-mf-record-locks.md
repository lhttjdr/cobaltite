---
id: T0672
title: Micro Focus - record locks per opening, relative and indexed files, in run (split piece 3)
state: blocked
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.8
depends: [T0666]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0666-record-store
---

## Brief

Piece 3 of section 7: lock table, status 9/068, WRITELOCK, NODETECTLOCK, RETRYLOCK. Lifts the refusals of T0641 for AUTOLOCK, FILESHARE, MS LOCKING and LOCK MODE inside a run unit. Correction to T0628: AUTOLOCK or FILESHARE alone give one lock, not several.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time


## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-26 21:04 pm: dispatched, code first, no box.

## Notes

- 2026-12-26 runtime-engineer (from the review of T0666): the panic `expect("the record exists")` in keyed.rs is fixed by T0764 (points UFI028, and UFI030 for GnuCOBOL), also for indexed files with one store. T0672 brings the tests by programs, in run and Java, of changes which another opening sees, and of status 39 for other keys or lengths: no program reaches them before the refusals are lifted.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
