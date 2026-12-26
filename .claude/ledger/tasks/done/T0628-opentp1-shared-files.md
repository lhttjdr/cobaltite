---
id: T0628
title: "OpenTP1: files shared by the processes of a run (write-through of indexed and relative files, record locks between processes)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
started: 2026-12-26 11:55
actual_min: 3
progress: 100
state: merged
worktree: ../koopa-rs-t0609-opentp1-files
branch: t0609-opentp1-files
depends: T0607
updated: 2026-12-26 14:47
commits: 0496d56f1
claims: crates/cobaltite-runtime/src/keyed.rs, files; crates/cobaltite-interp/src/opentp1.rs
---

## Brief

T0607 refuses an OPEN of a file which another process of the run has open, unless both only read (tasks/T0607-opentp1-spp-mainloop.md, Open): indexed and relative files are held in memory and rewritten whole at CLOSE. A client and an SPP using the same file is valid code. Make the files write through (or share one open file between the processes), with the file status and lock rules of the dialect's manual; note that UNLOCK assumes one run unit (files.rs:231). No change of speed or result for a program alone.

## Time
- 2026-12-26 11:55 → 2026-12-26 11:58 runtime-engineer (3 min; reading and part of piece A fell into the time of T0609)

## Log

- 2026-12-26 03:34 pm: created from the T0607 report.
- 2026-12-26 11:55 runtime-engineer: started.
- 2026-12-26 11:58 runtime-engineer: piece A written, uncommitted; patch 3-T0628.patch. B to D exceed the size the brief allows, so design and split in Result. progress 25% = one of four pieces, untested. needs EC2, and a PM decision on tasks for B to D.
- 2026-12-26 12:11 runtime-engineer: cases of FILESHARE and MS"2" between two processes added (4-review.patch), not run. They stand as $SET in STORE alone, as MS makes COMP of the other programs DISPLAY. needs EC2.
- 2026-12-26 14:47 runtime-engineer: committed 0496d56f1; workspace check 0 warnings; related tests 1926/1926 in 81 results (cli opentp1 45 and input; description, rules, runtime, interp whole; java unspecified, descriptions, two_files_on_one_path): sharing tests, piece A; pieces B to D are the design in Result, not written. Since the review only tests, the sentence on separate runs, and a renamed method (point to decide in data.rs, so that the registry test finds the codes). Golden and NIST not run.

## Result

Committed 0496d56f1 and tested on EC2; where the text below says uncommitted or untested, it is of before.

Piece A only; B to D are a design (below) and not written. Uncommitted; patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/opentp1-281/3-T0628.patch` (on top of patches 1 and 2). Needs EC2: nothing is compiled or tested.

Finding: for Micro Focus without AUTOLOCK, FILESHARE or MS, the pages give the second opener the status 9/065, not a shared file (HRLHLHCPRO01U019, HRLHLHPDFA07, BKFHFHSHAFS002 "other users"). So the case of the brief, a client and an SPP both with OPEN I-O, is valid code whose second OPEN fails. Sharing exists only with those directives or with LOCK MODE / SHARING.

- **A, written:** when both files are shared by their mode alone, the OPEN of another process gets 9/065 from the rule of T0641 instead of a refusal (Net Express 3.0 / Server Express 1.0 on). The file stays untouched. Changed: one_path.rs, connection.rs, interp files.rs, one test, docs in three languages. Still refused: AUTOLOCK and the like, MF up to level 10 (UFI024), other dialects.

Design of the rest:

- **B, one record store per path** for keyed files with several openers. Extend `SHARED`/`join`/`fetch`/`lend`/`leave` of keyed.rs (relative files only today) to indexed files, with `others` and `written`. Each opener keeps its own position, state and last record read. Save at the last CLOSE. Lend only when there is a second opener, so a program alone keeps its speed and result.
- **C, record locks per opener** (needs B): 9/068 on READ, REWRITE and DELETE of a locked record (BKFHFHSHAFS012); AUTOMATIC releases at the next access; WRITELOCK and FILESHARE keep several; UNLOCK (HRLHLHPDFC0A) and COMMIT per run unit (files.rs, near line 231). Page BKFHFHSHAFS003 (record locks) is not in reference/: fetch it first. This also lifts the refusal of T0641 within one run unit (`is_locked` in one_path.rs).
- **D, sequential files with AUTOLOCK, and LOCK MODE / SHARING clauses** for MF (refused before a run today; needs C). Other dialects stay refused between processes until their pages are read.
- Order B, C, D. B alone must not lift a refusal: shared records without locks would give wrong results.

EC2: commands of T0609, and
1. `cargo test --locked --no-fail-fast -p cobaltite-runtime one_path`
2. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_one_path`
3. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus two_files_on_one_path`

## Notes for others
- 2026-12-26 11:15 pm: dispatched, code first without the box (batch 281).
- 2026-12-26 11:58 pm: written; sent to review.
- 2026-12-26 11:58 pm: T0628 is narrowed to piece A (the status 9/065 for a second process). B and C are T0666, D is T0667.

## Review
- 2026-12-26 12:03 reviewer: **PASS** for piece A (read only, nothing compiled).
  - HRLHLHCPRO01U019 names file connectors of the same or another run unit, so 9/065 holds between processes; OUTPUT, I-O and EXTEND are exclusive, INPUT twice is shared.
  - OPEN OUTPUT creates the file at once (keyed.rs:459), so the second OPEN finds the holder. AUTOLOCK, MF:10 and GC stay refused, each with a test at the OPEN.
  - The table of one_path.rs (T0641) is unchanged; a program alone returns before the new comparison.
  - Not tested: FILESHARE and MS between processes, which the docs name with AUTOLOCK (same branch; minor).
- 2026-12-26 12:03 pm: review PASS; needs EC2 (batch 281). The author adds a small missing test.
- 2026-12-26 12:12 pm: pieces B to D are decided: T0666 and T0667. This task ends with piece A.
- 2026-12-26 12:13 reviewer: FILESHARE and MS"2" between two processes are tested at the OPEN (3 pairs of modes each). PASS stays.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:47 pm: committed 0496d56f1, green on EC2; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
