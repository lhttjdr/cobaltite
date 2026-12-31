---
id: T1134
title: Micro Focus - CHAIN is refused
short: MF：CHAIN 语句
state: review
priority: high
size: L
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1134
branch: t1134
depends: [T0886]
claims: []
progress: 55
actual_min: 15
started: 2026-12-31 08:03
updated: 2026-12-31 09:12
---

## Brief

Cut out of T0886: the statement CHAIN. Existing rows: CALLS-145..147 (design/cases/calls.tsv:146-148), STR-189 (program-structure.tsv:190), LIB-052 (library-routines.tsv:54); new rows CALLS 1793-1810 (row-ids.md:251). Open by page: EXTERNAL data after CHAIN, open SQL connection, CICS, cobaltite test — all refused as "not yet" (PM D2/D3).
PM decisions (2026-12-31, updated after the feasibility return): D1 HRLHLHPDF806 "moves the value" governs over HRLHLHPDF804 BY REFERENCE (new-run-unit buffer + COBOL MOVE; contradiction and choice in study/design/guide); D2/D3 no-page cases (EXTERNAL data/files after CHAIN, open SQL connection, CICS, cobaltite test) refused "not yet" (unregistered, told at point; design gives place and condition); D4 MF only; D5 CALL PROGRAM/DG/NOCANCEL stay refused; D6 lint follows check's rules; D7 revised — Java parity in separate task S1j later; in S1 Java refuses CHAIN "not yet" with the three_ways exception and guide sentence; D9 CHAIN from nested refused "not yet". **T1134 = S1 only: Rust run + compiled core CHAIN + CHAINING, size L 5.5-6 h (raised from 3.5 h), docs (guide en/zh/ja, compatibility, tested example, Changed-results) included so S1 is mergeable alone**; add rows for self-CHAIN, CHAIN of a contained program, item target with USING (S1), ENTRY name/LIB-052 (S3). S1j (Java), S2 (USING forms/refusals 2.5 h), S3 (names/analysis 1.5 h), S4 (evidence/open points 0.5-1 h) are separate tasks later. Design answers P1-P14 in selfcheck/T1134-points.md (§9 Checked).

## Log
- 2026-12-31 08:03 task-investigator: loop 0 study started; binary 2026-12-30 12:41 probed on CHAIN programs in /tmp/t1134; pages HRLHLHPDF806/804/805/602, HRCDRHCDIR3F, HRLHLHDDGI01U914, HRCDRHCDIRCF, HRCLRHCALL4E, VC 12.0 en re-scan (71,997 html files); value-vs-storage contradiction found; calls.tsv has only CALLS-145..147 for CHAIN (+ LIB-052, STR-189), not 48 rows; no T1134 row-id range in row-ids.md.
- 2026-12-31 08:13 task-investigator: studies/T1134.md written (105 lines): 8 sections, 11 assumptions, 4 slices 9 h (S1 3.5, S2 2.5, S3 1.5, S4 1.5), 9 decisions; gate study submitted.
- 2026-12-31 08:14 task-investigator: PM decisions D1-D9 and row ids CALLS 1793-1810 recorded in studies/T1134.md sections 5-8 (D1 copy of identifiers in S1 for CALLS-145/STR-189; S2 other USING forms/refusals; T1134 = S1 3.5 h; S2/S3/S4 separate tasks later); brief corrected (rows, decisions, cut); Affected and assumptions updated (3,6,7,9,11 decided); resubmitted study gate (109 lines).
- 2026-12-31 08:24 feasibility-checker: **study RETURN**. Checked in studies/T1134.md §9: A1 proved but a new End::Chain touches 44 files mentioning End::Call; A2 refuted as reuse without new machinery (unload refuses active programs in interp/native/java; compiled needs unwind + @main loop + cbl_stop per last program; Java starts() marks CALLS-145/STR-189 targets called, main-ness static, no run-unit reset); A3 refuted as without new storage (need new-run-unit buffer + MOVE; compiled meta has no parameter kinds for an item target); A7 refuted as stated (is_suite only first program of suite source); A4/5/8 open; A6/9-11 proved. Cut: docs held in S4 make S1 unmergeable (task-work rule); self-CHAIN/contained/ENTRY/LIB-052 refusals missing; S1 3.5 h too low (~5.5-7 h, or split Java under D7). selfcheck/T1134-points.md written (P1-P14 for S1).
- 2026-12-31 08:26 task-investigator: study revised per PM after the return (135 lines incl. §9): cut T1134 = S1 Rust run + compiled core CHAIN + CHAINING only, L 5.5-6 h; Java parity separate task S1j later, Java refuses "not yet" in S1 with three_ways exception + guide; docs (guide en/zh/ja, compatibility, tested example, Changed-results) in S1; rows added for self-CHAIN, contained (HRLHLHPDF806), item target with USING, ENTRY/LIB-052 (S3); refuted A2/A3/A7 and open A4/A5/A8 integrated (new End::Chain 44 readers, cancel-all vs active unload, interp run_at, compiled unwind/@main loop/per-program cbl_stop, D1 buffer+MOVE/meta kinds, unit-test runtime flag); sections 3, 5, 6, 7, 8 rewritten; resubmitted study gate.
- 2026-12-31 08:28 feasibility-checker: **study PASS** (round 2). Revised studies/T1134.md (135 lines): cut S1 = Rust run + compiled core CHAIN + CHAINING, L 5.5-6 h, docs in S1 so S1 mergeable alone; Java refuses "not yet" in S1 with three_ways exception (use not_yet.tsv) + guide; S1j/S2/S3/S4 separate later. A1 proved; A2/A3/A7 refuted and integrated; A4/A5/A8 open design questions in P1-P14. selfcheck/T1134-points.md remains the design checklist.

## Time
- 2026-12-31 08:03 → 2026-12-31 08:14 task-investigator (11 min)
- 2026-12-31 08:24 → 2026-12-31 08:24 feasibility-checker (clock showed 08:24 throughout; reading only, no pool)
- 2026-12-31 08:24 → 2026-12-31 08:26 task-investigator (2 min, revision after return)
- 2026-12-31 08:26 → 2026-12-31 08:28 feasibility-checker (2 min, study round 2)
- 2026-12-31 08:28 → 2026-12-31 08:49 internal-designer (21 min, design loop)
- 2026-12-31 09:04 → 2026-12-31 09:12 internal-designer (8 min, design return 1 fixes)

- 2026-12-31 08:40 internal-designer: design loop 1 started on main d1f24ca23 (origin/main and origin/next both d1f24ca23; no rebase needed), worktree /home/demo/Workspaces/koopa-rs-t1134 branch t1134. Read study §1-9, selfcheck/T1134-points.md P1-P14, cases.md, design/README.md, code at all End::Call readers, interp run_at/leave/unload/cancel/call/arguments, llvm emit call/unwind/cbl_stop/@main, native meta/programs/cbl_move, java translate/World::starts, refusals.rs/check --for, library refused_routines, unit_test flag; pages HRLHLHPDF806/804/805/HRLHLHDPF602 extracted.
- 2026-12-31 08:44 internal-designer: wrote design/calls.md "CHAIN and the CHAINING header" (parts, data/states incl. End::Chain, new-run-unit buffer Machine.chain_buffer and @chainarg globals, native ChainNext, OfDialect chain, Java early refusal, steps 1-10, P9 reader table, refusals with exact words, valid-neighbours table, known limits, docs/tests plan), edited design/program-structure.md:90, design/mf-names-of-programs.md:11, design/mf-library-memory.md:335, calls.md:270,442; rows CALLS-1793..1810 and 1825..1845 added, CALLS-145..147, STR-189, LIB-052 updated. Decision on P2: item target with USING refused "not yet" in S1 (no meta field, VERSION stays 55). D2 EXTERNAL/SQL/CICS static pre-run refusal; D3 unit-test runtime at CHAIN; D9 nested chaining program lowering refusal; literal self/contained/ENTRY refused at lowering, item at statement; library literal before run via refused_routines.
- 2026-12-31 08:46 internal-designer: today.log (existing binary on CHAIN, neighbours, GC, check --for, compile/java) and rule-against-rows.log (python model of S1 rule, 42 of 42 rows agree) written to selfcheck/T1134-logs; matrix.tsv generated by script (38 cells); design.tsv with reader/valid/refusal/claim/when/told/control/question covering P1-P14; local-run docs green (design_cases 5/5, docs_contents 3/3, manual_pages 3/3).
- 2026-12-31 08:49 internal-designer: design committed on t1134 97d9edb5d; gate design submitted.
- 2026-12-31 09:04 design-reviewer RETURN (14 findings): compiled active of leaving main stays 1 / chain_next not taken; CHAINING accepted without MF gate; libraries::refused wording for CHAIN and rules crate change unnamed; pointer message mismatch table vs row; unreachable not-a-program and missing parameter refusal; UCA079 text; rows missing for refusal-with-phrase, item/cross-source ENTRY, cross-source D2/target/items, CICS other program, target RETURNING, directives, COMP overflow, unbounded parameter; check --for compile via Gen::all; ir/statements coverage; D1 MOVE comp_overflow/overlap rules; chain dialect rule did not exist; guide CALL PROGRAM row 635 zh/ja 647; Java order; chainUsing node names and is_dynamic; case-text/not_yet updates; analyze/indexer matrix cell.
- 2026-12-31 09:12 internal-designer: fixed all 14 in design/calls.md (new section text: active accounting cbl_came_back(0)/dispatch, cbl_chain_main takes chain_next, cancel-all leaves active; CHAINING gate chain=micro-focus; new libraries::chain_refused; By::Chain; chainUsing children walk; Program::parameter_places + Meta.returning VERSION 56; D1 MOVE of chaining program incl comp_overflow_undefined and no overlap; Gen::all refusals; statements.rs counted coverage; CICS/EXTERNAL/SQL any program in run; refusals table and docs/tests plan incl docs/using/calls.md 635 zh/ja 647, case-text and not_yet updates); mf-names-of-programs updated; rows 1826 phrase, 1831 new library text, 1846..1859 added (item/cross ENTRY, cross target, item missing, cross EXTERNAL, CICS other program, target RETURNING, CASE/FOLD/UCA082/MAPNAME/TRUNCCALLNAME, COMP overflow, unbounded param), LIB-052 updated; model 56/56, matrix 51 cells, today.log more probes; docs local green; commit a14472b2b on t1134.

## Result
Loop 0 study: studies/T1134.md (135 lines incl. feasibility §9). T1134 = S1 only: Rust run + compiled core CHAIN + CHAINING, size L, 5.5-6 h, docs in S1 so mergeable alone; Java refuses CHAIN "not yet" in S1 with three_ways exception and guide (parity task S1j later). Rows CALLS-145..147, STR-189 + CALLS-1793..1810 (add self-CHAIN, contained, item target with USING, D2/D3/D4/D9 refusals); ENTRY name/LIB-052 in S3. Refuted assumptions A2/A3/A7 and open A4/A5/A8 integrated in section 6; design answers P1-P14 in selfcheck/T1134-points.md. S1j/S2/S3/S4 separate tasks later. Gate study resubmitted (round 3) 2026-12-31 08:26. No product code, no commit.

## Notes for others
- Design loop 1 returned at 09:04; loop 1 fixes committed a14472b2b on t1134 (design/calls.md, design/cases/calls.tsv, library-routines.tsv, mf-names-of-programs.md); ledger selfcheck T1134-design.tsv (57 lines), T1134-matrix.tsv (51 cells), logs today.log + rule-against-rows.log (56/56). Base d1f24ca23 (origin/main = origin/next).
- Needs: PM extends row-ids.md for CALLS 1846..1859 (14 rows required by review: item/cross-source ENTRY, cross-source target, item missing, cross-source EXTERNAL, CICS other program, target RETURNING, CASE/FOLD-CALL-NAME/UCA082/MAPNAME/TRUNCCALLNAME, COMP overflow, unbounded parameter).
- Row ids CALLS 1793-1810 registered in row-ids.md:251 (18 rows); brief's "48 rows" corrected to CALLS-145..147, STR-189, LIB-052 + 18 new rows; T0886 table rows "CHAIN of itself/contained/INTLEVEL" become new rows in S1 (self, contained) / S2 (INTLEVEL).
- selfcheck/T1134-points.md P1-P14 is the design checklist for S1.
- Worktree /home/demo/Workspaces/koopa-rs-t1134 untouched (clean, no commits).
