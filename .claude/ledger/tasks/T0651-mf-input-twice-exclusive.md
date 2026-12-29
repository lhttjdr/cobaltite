---
id: T0651
title: Micro Focus - two OPEN INPUT of one path with LOCKING IS EXCLUSIVE
short: 同一文件打开两次
state: planned
priority: high
owner: manual-researcher
size: S
estimate_h: 0.5
depends: [T0641]
batch: 299
---

## Brief

Two OPENs for INPUT on one path give 00, also with LOCKING IS EXCLUSIVE and the MS directive. No page found settles it.

- For 9/065: LOCK MODE IS EXCLUSIVE shares with no other in any mode (BKFHFHSHAFS002, HRLHLHPDFA07).
- Against: the MS pages (HRLHLHDMSO01U913, U914) say only "exclusive lock", and make it the default of sequential files, so every second INPUT of such a file would fail.
- Search the older manuals and the Microsoft COBOL compatibility pages; then settle it or register a point.

## Log

- 2026-12-26 09:42 pm: created from the review of T0641.
- 2026-12-26 09:54 pm: add here a test: a program called after the EXTERNAL file was opened does not count for that open file (all three back ends do so; review of T0641).
- 2026-12-26 12:38 pm: research of T0666: LOCK MODE IS EXCLUSIVE with two INPUTs is settled (second gets 9/065; done in T0667); MS LOCKING IS EXCLUSIVE is not settled by any page.

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows FBR-120 to 130 in `design/cases/rules-to-code.tsv`, evidence `micro-focus.md#ms-locking-exclusive-input`, commit ecfaad248 on t0997-mf-research. Written LOCKING IS EXCLUSIVE or NO LOCKING: the second INPUT gets 9/065 (HRLHLHPDF61F defines the exclusive mode). A sequential file without the clause, and line sequential: the pages contradict each other, a new point (refused; unguaranteed 00). The EXTERNAL test asked for in the log is FBR-130.
