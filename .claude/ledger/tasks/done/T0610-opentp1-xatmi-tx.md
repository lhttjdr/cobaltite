---
id: T0610
title: "OpenTP1: XATMI/TX"
owner: runtime-engineer
priority: high
size: L
estimate_h: 3
started: 2026-12-26 21:04
updated: 2026-12-27 08:01
actual_min: 57
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0610-opentp1-xatmi
branch: t0610-opentp1-xatmi
commits: [27a0aadcd]
depends: T0589
claims: OpenTP1 runtime (XATMI, TX)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time

- 2026-12-26 21:04 → 21:21 runtime-engineer (17 min)
- 2026-12-27 04:05 → 04:24 runtime-engineer (19 min)
- 2026-12-27 04:23 → 04:41 (usage limit) runtime-engineer (18 min)
- 2026-12-27 08:01 → 08:04 runtime-engineer (3 min)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-26 21:04 pm: dispatched, code first, no box.

- 2026-12-27 04:05 pm: dispatched, code first (box off).

- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
- 2026-12-27 runtime-engineer: code (tx.rs, xatmi.rs, interp), registry points, TPRETURN.cpy, tests (`apps/cobaltite-cli/tests/xopen/mod.rs`), docs en/zh/ja written; read twice, nothing compiled. Patch saved. State blocked: needs EC2. Estimate raised from 2 h to size L: about 2500 lines.

- 2026-12-27 04:36 runtime-engineer: on main 138c32b26, codes UTP024 to UTP029, totals and inventory solved. First run: opentp1 57 passed, 0 failed, cargo check without warnings, Unspecified.java as generated.
- 2026-12-27 04:36 runtime-engineer: review findings 1 to 5 and both doubts fixed: UTP024 for all nine calls of TX; only SPACES is no type; after TPRETURN only EXIT PROGRAM or GOBACK (UTP028, before the next block runs); trn-expiration-time 0 refused with xatmi-services, and TXINFORM without it; UTP029 with a service program tested; evidence names PCBL0163 against PROG0196 and TPNOTRAN with a wrong type.
- 2026-12-27 08:01 runtime-engineer: the runs before the usage limit were on exactly the saved patch and had finished; read at 08:01, all green; committed 27a0aadcd.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Executed: TPCALL, TPSVCSTART, TPRETURN (PCBL0168, PCBL0176, PCBL0174) and the nine calls of TX (PCBL0180 to PCBL0188). New keys: `[[opentp1.xatmi-services]]`, `[[opentp1.records]]`, `trn-expiration-time`.

Runs on EC2, 2026-12-27 04:36 to 04:41, all green, 0 failed:

- cobaltite-cli: opentp1 57, unspecified 19. After it only the generated Unspecified.java changed.
- cobaltite-java unspecified 2, descriptions 5; cobaltite-rules manual_pages 3, unspecified 21, docs_contents 3; cobaltite-backend project 16; cobaltite-description, -copybooks and -interp whole: with these 1666 passed.
- cargo check --workspace --tests: no warnings.
- Not run: the full merge test.

## Notes for others

- Not yet: a service of XATMI in `[[opentp1.requests]]` (a run which is itself an SPP of XATMI). It is refused when the description is read.
- For reference/: X/Open The TX Specification (C504, April 1995, 295 KB), https://pubs.opengroup.org/onlinepubs/9694999599/toc.pdf, and The XATMI Specification (C506, November 1995, 784 KB), https://pubs.opengroup.org/onlinepubs/9694999399/toc.pdf, both free to download without an account. Terms, page ii of both: "All rights reserved. No part of this publication may be reproduced, stored in a retrieval system, or transmitted, in any form or by any means … without the prior permission of the copyright owners." So keep them like the vendor manuals: README row and SHA256SUMS, file not in git.
- Time limits (TRANSACTION-TIMEOUT, blocking timeout) are not observed; the guide says so.

### Review

2026-12-27 04:27 reviewer: RETURNED, by reading only (patch read while the codes became UTP024 to UTP029). Statuses, areas, flags, joins, TPESVCERR/TPESVCFAIL/TPEOTYPE rollback, chained/unchained and branch TXROLLBACK agree with PCBL0163 to PCBL0188.

1. tx.rs:71: TXCLOSE and TXINFORM together with CBLDCTRN are executed without a word. PROG0197 (5.2.3 (1)) forbids dc_trn_ with "TX_関数", which are all nine (table 5-6), and asks for one of the two only. The guide says "are possible" next to that page. No test drives it. Refuse them as UTP024 too, or make it part of the point; correct opentp1.toml, evidence and guide (en, zh, ja).
2. opentp1.rs:832: UTP028 stops only calls of OpenTP1 after CALL 'TPRETURN'. PROG0192 does not guarantee any processing after it ("何らかの処理"). A direct CALL 'TPRETURN', then REWRITE or DISPLAY, then GOBACK runs, and the client gets TPOK. Refuse, or say it in the point and the guide.
3. xatmi.rs, sent(): REC-TYPE goes through up_to_space, which also ends at X"00". REC-TYPE of LOW-VALUES, or with a leading space, is taken as SPACES: the record is dropped and the service is called without data, TPOK. PCBL0168 and PCBL0174 say this of SPACES only. No test.
4. PROG0190 (5.1.5) requires trn_expiration_time other than 0 for XATMI. With xatmi-services, 0 is accepted and a missing one makes TXINFORM give 0. The test of xatmi in transactions pins +000.
5. docs/unspecified-behaviour.md (en, zh, ja): "the call is refused before anything of it is executed" is wrong for UTP029 with a service program, which has run by then. UTP029 is tested only with services which the description answers.

Doubts: note 4 of table 4-2 (PCBL0163) asks atomic_update=Y for TXBEGIN and the others, against PROG0196; the evidence does not name the conflict. TPCALL with TPNOTRAN and a wrong type or rollback-only = true still makes the transaction roll back (note 4 of PCBL0168 against the text of TPNOTRAN); not tested.

No finding: TPRETURN.cpy (own text, two statements), Java and native refusal, guide example and its test, time limits, compatibility row, en/zh/ja.

2026-12-27 08:02 reviewer, second look at 27a0aadcd, by reading only: PASS. All five findings and both doubts are resolved, each with a test and in en, zh and ja.

- After TPRETURN: run_at checks each block before it runs; CALL ends its block, so nothing slips through. Only jumps, PERFORM, the end of a paragraph, GOBACK/EXIT PROGRAM pass; STOP RUN passes the check and is refused as UTP006.
- LOW-VALUES as REC-TYPE: TPESYSTEM by note 4 of PCBL0168 (a type which the service cannot use); only SPACES is no type by the text of PCBL0168. In TPRETURN it gives TPESVCERR (PCBL0174, errors in the arguments).
- Missing trn-expiration-time: TXINFORM is refused with xatmi-services, before it sets anything, unless TXSETTIMEOUT set a value; without xatmi-services 0, the default of the system definition.
- Not blocking: no test has a DISPLAY after a PERFORM whose paragraph called TPRETURN (only the good case, OTHERPGM), nor STOP RUN after TPRETURN.
