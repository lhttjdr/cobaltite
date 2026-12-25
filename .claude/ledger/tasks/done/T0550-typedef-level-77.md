---
id: T0550
title: "MF: accept TYPEDEF at level 77 (elementary), as level 01"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 15
progress: 100
state: merged
updated: 2026-12-25 18:20
worktree: ../koopa-rs-t0550-typedef-77
branch: t0550-typedef-77
depends: T0505
commits: 6c1eaa3be 43e7d713c
claims: crates/cobaltite-semantics build.rs (TYPES_TYPEDEF_LEVEL), semantics typedef tests, docs typedef.md (en/zh/ja), compatibility README, docs using/json.md (typedef-level row), interp+java tests micro_focus.rs
---

## Brief

PM ruling, which the user may override. It rests on T0549 (tasks/done/T0549-typedef-level-77.md, Result) and on the evidence section mf-typedef-level-77, already committed on this branch.
- Accept TYPEDEF at level 77 for elementary items in every Micro Focus version, the same as level 01.
- Levels 02–49 stay refused with TYPES_TYPEDEF_LEVEL.
- Basis: the call-prototype example says level 77 on purpose ("Level 77's that map all the basic C data types to COBOL typedefs": HRLHLHEXAM02, HRLHLHEXAM01, lhexam02.htm, COBOL 3.2 Additional Topics p. 51). Micro Focus's own h2cpy writes level-77 typedefs (prh2cp.htm; COBOL 3.2 User Guide p. 60). No COBCH message ties TYPEDEF to a level. The 01-only syntax rule (HRLHLHPDF40P, lrpdf4.htm) is the only voice against.

The branch is based on t0536-mf-grammar-followups (b66ed7f79, ready to merge), so it already has T0505's call-prototype build.

Done means:
- micro_focus_typedef_at_level_77_hrlhlhexam02: the manual's sample.cpy with its level-77 TYPEDEFs, as written, checks with 0 issues. The test names HRLHLHEXAM02, HRLHLHEXAM01 and prh2cp.htm.
- A level-05 TYPEDEF is still refused (HRLHLHPDF40P).
- Run and Java also handle a level-77 typedef used in a program: run, or refuse before running.
- typedef.md and the compatibility row in en/zh/ja.
- 0 warnings; semantics and parser dialect tests pass on EC2; commit only green.

## Time
- 2026-12-25 17:45 → 17:51 (6 min) runtime-engineer
- 2026-12-25 18:07 → 18:10 (3 min) runtime-engineer
- 2026-12-25 18:14 → 18:20 (6 min) runtime-engineer

## Log
- 2026-12-25 17:46 read brief, evidence mf-typedef-level-77, build.rs typedef_of_micro_focus (level != 1 refused), parser test micro_focus_call_prototype_without_headers_hrlhlhexam02 (parser already takes 77 TYPEDEF).
- 2026-12-25 17:48 code: build.rs accepts level 01 and 77 (comment names HRLHLHPDF40P, HRLHLHEXAM02/01, lhexam02, prh2cp); message now "TYPEDEF is only for an item of level 01 or 77, not of level NN"; ids.rs description and docs/{,zh/,ja/}using/json.md row updated (json.md outside claims, one row each, no running task claims it).
- 2026-12-25 17:50 tests (uncommitted, not yet run): semantics typedef.rs micro_focus_typedef_at_level_77_hrlhlhexam02 (edited sample.cpy of HRLHLHEXAM02 as written + the example caller with DATA DIVISION added and ws-parm -3 fixed: 0 issues, sizes 4/8/4; 77 typedef in an ordinary program; levels 02/05/49 refused), typedef_clause message updated; interp micro_focus.rs typedef_at_level_77_hrlhlhexam02 (run 00042/00007, type no data item, level 05 refused); java micro_focus.rs typedef_at_level_77_hrlhlhexam02 (run = Java; level 05 not translated).
- 2026-12-25 17:51 docs en/zh/ja: typedef.md bullet; compatibility README new section "TYPEDEF at level 77 of Micro Focus" (before Products). Box down: state waiting-for-box. progress 70% (code+tests+docs written; check/tests/commit left).
- 2026-12-25 18:09 EC2: check 0 warnings; typedef 20/20, interp typedef 1/1, java typedef 2/2, parser dialects micro_focus 89/89, manual_pages 3/3. Committed 6c1eaa3be; state review.
- 2026-12-25 18:14 reviewer (6 min, 18:11-18:17): MUST-FIX. Evidence commit 85869f0da clean: no markers, en/zh/ja +20 pure additions at the end, no duplicate anchors or sections (46 headings each), SHA256SUMS +11 unique lines, 3 sampled hashes OK against the main checkout; nit: no blank line before `<a id="mf-typedef-level-77">` in all three. Defect: build.rs:1058 accepts every level-77 TYPEDEF, not only an elementary one; entry() pushes a 77 onto `open` (build.rs:1184) and nothing refuses a subordinate of a 77, so `77 T IS TYPEDEF.` followed by `05 A PIC 9.` gives a group type of level 77 silently, against the ruling and the docs ("on an elementary item"); no test covers it. Fix: refuse TYPEDEF on a 77 that has subordinates (or subordinates of a 77 in general) with a test at that place. The rest is OK: MF only (micro_focus_types guard), 02/05/49 refused at their place, run = Java test, 05 refused before run and translate, page IDs named, docs en/zh/ja. Nit: the test comment records the added DATA DIVISION and the ws-parm -3 fix, but not the omitted display lines or the inlined copy.

- 2026-12-25 18:20 review must-fix: the claim does not hold. entry() pops a level-77 item for any level 02-49 (build.rs:1113, `level >= level`), so a 77 is never a parent; `77 T IS TYPEDEF. 05 A PIC 9.` gives Sure check.data.no-level-01 "level 05 item without a level 01 item" (twice) plus layout "length of T not known: no PICTURE" (measured on EC2: a first attempt added a TYPEDEF-only refusal, which was unreachable, and was removed). Pinned instead by tests (semantics, interp); typedef.md en/zh/ja says so. General refusal under any 77 already exists in every dialect. Nits done (blank line before anchor en/zh/ja; test comment: copy inlined, some DISPLAY lines dropped). EC2: check 0 warnings; typedef 20/20, interp micro_focus typ 6/6, java typedef 2/2, manual_pages 3/3. Committed 43e7d713c; review.

- 2026-12-25 18:23 reviewer (3 min): PASS on 43e7d713c. My 18:14 must-fix was wrong: entry() pops a 77 off `open` for any later level 02-49 (build.rs:1112, `level >= level` with 77 >= any of them), so a 77 never becomes a parent. New tests check DATA_NO_LEVEL_01 (Sure) and the no-PICTURE length issue in semantics, and the refusal in interp; 88 under a level-77 type is accepted. Nits fixed: blank line before the anchor in en/zh/ja, and the caller edits recorded in full. typedef.md en/zh/ja got the "stays elementary" sentence.

## Result
Committed 6c1eaa3be and 43e7d713c (review: a level-77 TYPEDEF stays elementary; items after any 77 are already refused with check.data.no-level-01, now pinned by tests) in t0550-typedef-77 (on 85869f0da evidence, b66ed7f79 T0536/T0505). TYPEDEF at level 77 accepted for MF (build.rs), levels 02-49 refused with the new message "... level 01 or 77 ...". EC2: cargo check --workspace --tests 0 warnings; semantics typedef 20/20; interp micro_focus typedef 1/1; java micro_focus typedef 2/2; parser dialects micro_focus 89/89; rules manual_pages 3/3. Docs: typedef.md, compatibility README section, using/json.md row (en/zh/ja). Outside the literal claims: interp and java micro_focus.rs tests, using/json.md (one row).


## Notes for others
- 2026-12-25 17:45 pm: created from T0549 ruling; dispatched (code first; box next round).
- 2026-12-25 17:52 pm: code written, untested; claims widened (json.md, interp/java micro_focus.rs; no running task holds them). Needs ~0.4 h box.
- 2026-12-25 18:11 pm: 6c1eaa3be verified; review dispatched (incl. the evidence commit and the marker clean-up).
- 2026-12-25 18:14 pm: review must-fix (77 with subordinates becomes a group type). Sent back.
- 2026-12-25 18:21 pm: 43e7d713c verified; author disputes the must-fix (77 popped for any later 02-49, build.rs:1113) with pinning tests; re-review sent.
- 2026-12-25 18:22 pm: re-review PASS (must-fix withdrawn); ready-to-merge (43e7d713c, includes T0505/T0536 base).
- 2026-12-25 18:56 pm: in batch 268 (merge-tester).
- 2026-12-25 19:11 pm: merged in batch 268 (main 9aeef6825).
