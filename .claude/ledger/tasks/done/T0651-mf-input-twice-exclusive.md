---
id: T0651
title: Micro Focus - two OPEN INPUT of one path with LOCKING IS EXCLUSIVE
short: 同一文件打开两次
state: merged
priority: high
owner: manual-researcher
size: S
estimate_h: 0.5
depends: [T0641]
batch: 299
worktree: ../koopa-rs-t0651-exclusive
branch: t0651-exclusive
commits: [9514ea08c, 17061d480]
progress: 100
updated: 2026-12-30 11:07
---

## Brief

Two OPENs for INPUT on one path give 00, also with LOCKING IS EXCLUSIVE and the MS directive. No page found settles it.

- For 9/065: LOCK MODE IS EXCLUSIVE shares with no other in any mode (BKFHFHSHAFS002, HRLHLHPDFA07).
- Against: the MS pages (HRLHLHDMSO01U913, U914) say only "exclusive lock", and make it the default of sequential files, so every second INPUT of such a file would fail.
- Search the older manuals and the Microsoft COBOL compatibility pages; then settle it or register a point.

## Time

- 2026-12-30 07:41 → 2026-12-30 08:41 runtime-engineer (60 min)

- after the return, both tasks together: 2026-12-30 08:58 → 2026-12-30 09:19 runtime-engineer

## Log

- 2026-12-26 09:42 pm: created from the review of T0641.
- 2026-12-26 09:54 pm: add here a test: a program called after the EXTERNAL file was opened does not count for that open file (all three back ends do so; review of T0641).
- 2026-12-26 12:38 pm: research of T0666: LOCK MODE IS EXCLUSIVE with two INPUTs is settled (second gets 9/065; done in T0667); MS LOCKING IS EXCLUSIVE is not settled by any page.

- 2026-12-30 07:44 runtime-engineer: study and points read; attack rows written before the code; code: SELECT and OPEN with EXCLUSIVE give NoOther in the lowering, line sequential stays.

- 2026-12-30 08:41 runtime-engineer: precheck of 9514ea08c ok; self-check whole; logs in selfcheck/T0651-logs.

## Result

- 2026-12-30 09:19 after the return: 17061d480: FBR-128, 130, 133 run in each way; FBR-125 is a row of its own, unsettled. Precheck of ef29c73c1 ok, self-check whole.

Commit 9514ea08c in t0651-exclusive. Rows FBR-120 to 124 and 127 to 136 (132 to 136 are new ids, taken here: please enter them in row-ids.md).

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows FBR-120 to 130 in `design/cases/rules-to-code.tsv`, evidence `micro-focus.md#ms-locking-exclusive-input`, commit ecfaad248 on t0997-mf-research. Written LOCKING IS EXCLUSIVE or NO LOCKING: the second INPUT gets 9/065 (HRLHLHPDF61F defines the exclusive mode). A sequential file without the clause, and line sequential: the pages contradict each other, a new point (refused; unguaranteed 00). The EXTERNAL test asked for in the log is FBR-130.
