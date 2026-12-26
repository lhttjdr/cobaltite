---
id: T0667
title: Micro Focus - LOCK MODE, SHARING, OPEN WITH LOCK, READ lock phrases for a file opened once (split piece 1)
state: planned
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
started: 2026-12-26 12:25
updated: 2026-12-26 12:38
actual_min: 0
progress: 0
depends: [T0628]
---

## Brief

Piece D of T0628 (Result): LOCK MODE IS, SHARING, OPEN WITH LOCK and READ WITH [NO] LOCK are refused for Micro Focus; sequential files with AUTOLOCK too. Build on the record locks of T0666. T0651 (INPUT twice with EXCLUSIVE) belongs to the same pages.

## Time
- 2026-12-26 12:25 → 2026-12-26 12:38 manual-researcher (counted in T0666)

## Log

- 2026-12-26 11:58 pm: created from T0628.
- 2026-12-26 12:25 pm: research dispatched (no box needed).
- 2026-12-26 12:25 manual-researcher: started; research of the manual pages (T0666 and T0667 together).
- 2026-12-26 12:38 manual-researcher: research done; Result points to T0666. progress 100 is of the research only; no code written. state review.

## Result

Research only, no code. Everything is in the Result of `T0666-mf-shared-record-store-locks.md`.

- LOCK MODE, SHARING, OPEN WITH LOCK and the READ lock phrases: sections 1, 3 and 4. They can be done first, without the shared store, for a file opened once (split, task 1).
- Sequential files with AUTOLOCK: table in section 1; split, task 5.
- T0651: LOCK MODE IS EXCLUSIVE with two INPUTs is settled (9/065); MS LOCKING IS EXCLUSIVE is not (open point 6).
- 2026-12-26 12:38 pm: now piece 1 of the split in tasks/T0666-*.md, section 7; goes first. It also brings the pages of section 9 into reference/ (README row, SHA256SUMS) and the evidence text of section 10 in three languages. Settles T0651 for LOCK MODE. The sequential part is T0674.
- 2026-12-26 16:53 pm: progress set to 0: the 100 % was the research, the code is not begun.
