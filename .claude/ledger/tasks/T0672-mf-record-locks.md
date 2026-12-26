---
id: T0672
title: Micro Focus - record locks per opening, relative and indexed files, in run (split piece 3)
state: planned
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.8
depends: [T0666]
---

## Brief

Piece 3 of section 7: lock table, status 9/068, WRITELOCK, NODETECTLOCK, RETRYLOCK. Lifts the refusals of T0641 for AUTOLOCK, FILESHARE, MS LOCKING and LOCK MODE inside a run unit. Correction to T0628: AUTOLOCK or FILESHARE alone give one lock, not several.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
