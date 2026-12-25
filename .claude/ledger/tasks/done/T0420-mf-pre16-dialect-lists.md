---
id: T0420
title: "MF levels below 16: DIALECT\"MF\"/\"ANS85\" sets per product (SE 4.0 SP2 cyadir etc.)"
owner: manual-researcher
priority: medium
size: M
estimate_h: 2.0
actual_min: 47
started: 2026-12-25 17:05
updated: 2026-12-25 06:41
progress: 100
state: merged
worktree: ../koopa-rs-t0420-mf-pre16-dialect-lists
branch: t0420-mf-pre16-dialect-lists
depends: T0401
claims: crates/cobaltite-rules/src/options.rs
commits: [0a07e5729, f0f8263b3]
---

## Brief

After T0401, DIALECT"MF"/"ANS85" are refused at MF levels below 16 because their directive sets differ from 11.0 (e.g. SE 4.0 SP2 cyadir DIALECT"MF": no FASTINIT, has NOCOMS85, DBCS"3", SEG). Research the sets per product for levels below 16 (reference/micro-focus, amc SE40SP2 mirror), then implement them and lift the refusal where a page gives the set. Source: T0401 review Log.

## Time
- 2026-12-25 17:05 → 17:37 manual-researcher (32 min)
- 2026-12-25 06:19 → 06:25 manual-researcher (6 min)
- 2026-12-25 06:32 → 06:41 manual-researcher (9 min, review fixes)
- 2026-12-25 06:26 → 06:31 reviewer (5 min, review only, not in actual_min)
- 2026-12-25 06:42 → 06:43 reviewer (re-review, read-only, not in actual_min)

## Log

- 2026-12-25 pm: created from T0401 review must-fix 2.
- 2026-12-25 06:31 reviewer: review of 0a07e5729 (origin/main...0a07e5729, 13 files), read-only: MUST-FIX 1. Lists checked by script against the saved pages: MF_OLD_DIALECTS Se20/Se22 equal, in order, to the cyadir tables of SE 2.0, 2.0.11 SP1, 2.2 SP1 (67/79, 66/77); Se40To50 = amc SE40 (as a set), SE40SP2, SE50, Wayback nx50; Se51 = amc SE51, rocket SX5.1 WP2 and NE5.1 WP1; rhcdir53/5h level-12 values match. MUST-FIX (1) options.rs:712 and :726 (RECMODE_CAME_WITH_LEVEL_12), docs dialect-versions.md:284 and evidence/micro-focus.md:1045 (en/zh/ja): RECMODE"VSC23" is refused up to level 11 as "the pages up to level 11 have only F, V and OSVS", but the RECMODE page of cyadir of OC 4.1, SE 2.0, 2.0.11 SP1 and 2.2 SP1 describes VSC23 under Comments, with the same rule as rhcdir5h of level 12 (fixed if all records same length and/or RECORD CONTAINS). Take VSC23 at <=11 (with a test naming cyadir), or refuse with a true reason; fix the message and docs. SHOULD-FIX (2) options.rs:722, :728: the PERFORM-TYPE messages say the pages up to 11 have only MF, OSVS and RM; the same cyadir DIALECT tables set PERFORM-TYPE"VSC2" (VSC21/22) and "COB370" (COBOL370) without describing them: refusal is fine, wording should say so. (3) compatibility/README.md rows NE4.0, SX4.0SP1, 13-15: "DIALECT sets" added but the source cell names only Language References; cite rhcdirb7/rhcdirb0 (link #mf-dialect-before-16) and say NE4.0/SX4.0SP1/13-15 are inferred from bracketing books. (4) evidence/micro-focus.md:1052 "No browser search was needed" while NE3.0/3.1 and levels 1-9 stay refused for lack of a book (evidence.md step 2); DIALECT_WITHOUT_BOOK_NE_3 (options.rs:3516) does not say what was searched. NITS: options.rs:4630 unwrap_or(Err("")) is unreachable (computed twice); NOIBMCOMP5 of Wayback sx50 (2007, class new) called "a later WrapPack" without a source. OK: interp test change justified (old test asserted the refusal this task lifts; replacement covers 12-15 taken, 11 refused, <=10 refused, by $SET and from outside); refusals tested at their place with messages; tests name page IDs; zh/ja parity and CJK spacing clean; no ledger files in the commit; no visible warning risk (no fn inserted above an attributed test).
- 2026-12-25 06:43 reviewer: re-review of f0f8263b3 (11 files), read-only: PASS. (1) options.rs:715 VSC23 out of the level-11 refusal; taken at MF:11/SX2.2/OC4.1 in interp recmode_cob370_up_to_2_3_hrcdrhcdir5h (fixed with RECORD CONTAINS; comment cites cyadir RECMODE Comments) and at MF:11/SX2.2/10/OC4.1 in the rules unit test; messages and docs en/zh/ja say VSC23 under Comments. (2) PERFORM-TYPE messages: pages describe only MF, OSVS, RM; DIALECT tables set VSC2/COB370 undescribed; tests check the new text. (3) compatibility rows en/zh/ja cite rhcdirb7/rhcdirb0 via #mf-dialect-before-16 (anchor in all three, paths right); NE4.0, SX4.0SP1, 13-15 marked inferred. (4) search record names amc manuals.asp NE 3.0 J/4.0 J and T0435 browser search (#browser-search-t0435 comes with T0435); DIALECT_WITHOUT_BOOK_NE_3 says what was searched, tested at options.rs:6087/6135. Nits fixed: old_dialect looked up once (pure; level<=10 arm still first); NOIBMCOMP5 without invented WrapPack. Leftover nit, not must-fix: RECMODE"VSC22" at <=11 in no test loop (rules loop has VSC21, VSC24), pre-existing. Tests not run here (no cargo); still due on EC2.

## Result

Findings (manuals only; pages saved untracked in reference/micro-focus/other-books/t0420/):
- Level <=10: cyadir of Object COBOL 4.1 has no DIALECT directive; no directive books for levels 1–9 here. → every DIALECT refused.
- Level 11: cyadir of SE 2.0.11 SP1 and SE 2.2 SP1, one table: MF 66 items (MF"11", NOAPOST, SEG, NOCOMP, TERMPAGE, NATIVE"ASCII", SIGN"ASCII"), ANS85 77 items (CURRENT-DATE"MMDDYYYY", NODBCSOSSI). SE 2.0 adds NOAMODE to both, NESTCALL to ANS85. → refused for NOAPOST / CURRENT-DATE"MMDDYYYY" (not supported options). NE 3.0/3.1: no directive book → refused.
- Level 12, list A: online help rhcdirb7 (MF) / rhcdirb0 (ANS85) of SE 4.0, SE 4.0 SP2, SE 5.0 (amc SE40, SE40SP2, SE50) and NE 5.0 (Wayback nx50, 2006): the 5.1 list + NOAMODE, without COMP5-BYTE-ORDER"NATIVE" (MF) / DPC-IN-SUBSCRIPT (ANS85). rhcdir4e there: level 12, default MF"12"; rhcdir2p: default DIALECT"MF". → products NE4.0, SX4.0SP1, SX4.0SP2, NE5.0, SX5.0.
- Level 12, list B: rhcdirb7/rhcdirb0 of SE 5.1 (amc SE51), SE 5.1 WP2 and NE 5.1 WP1 (docs-be.rocketsoftware.com bundles serverexpress_dg_51wrappack2_html, netexpress_ug_51wrappack1_html), REUZE Developer 6.0d: word for word ED 2.1 HRCDRHCDIRB7/B0. COMP5-BYTE-ORDER (rhcdircd) and DPC-IN-SUBSCRIPT (rhcdircg) are new in SE 5.1. → level 12 alone, NE5.1, and 13–15 (5.1 and 2.1 agree; REUZE 6.0d reserved words reach MF14).
- Stale: Japanese cyadir of SE 4.0 SP2, 5.0, 5.1 repeats the 2.2 SP1 table; its MF page ends at level 11 (default MF"10"), contradicting the help of the same product. Not followed.
- PERFORM-TYPE (rhcdir53) at level 12 (SE 4.0–5.1, NE 5.1 WP1, REUZE): MF, RM, COB370, ENTCOBOL, OSVS, VSC2. RECMODE (rhcdir5h): F, V, OSVS, VSC21, VSC22, COB370, ENTCOBOL, MVS, OS390, VSC23, VSC24. Level <=11 (cyadir OC 4.1, SE 2.0, 2.2 SP1): MF, OSVS, RM and F, V, OSVS only.

Tests to pin (all to run on EC2): options.rs micro_focus_dialects_before_16_rhcdirb7_rhcdirb0, micro_focus_levels, micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc; interp micro_focus_dialects.rs dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0, recmode_cob370_up_to_2_3_hrcdrhcdir5h, perform_type_cob370_up_to_4_0_hrcdrhcdir53; manual_pages.

Commands: ec2.sh t0420-mf-pre16-dialect-lists 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-rules --lib micro_focus && cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dialects && cargo test --locked -p cobaltite-rules --test manual_pages && cargo check --locked --tests -p cobaltite-rules -p cobaltite-interp'.

Committed 0a07e5729 (branch t0420-mf-pre16-dialect-lists), green on EC2: rules lib micro_focus 30/30, interp micro_focus_dialects 8/8, manual_pages 3/3, check 0 warnings. Evidence section, README row and SHA256SUMS lines included (PM made those paths shared, append-only).

## Notes for others
- 2026-12-25 06:25 manual-researcher: items (1) and (2) of the 05:37 note are done in 0a07e5729; (3) MF_LEVELS granularity and (4) the interp test file edit still stand.
- 2026-12-25 05:37 manual-researcher → PM: (1) reference/micro-focus/other-books/t0420/ (44 files, untracked in the main checkout) needs a README row and SHA256SUMS lines; the lines are ready in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/t0420-sha.txt. Held back: T0435 claims reference/**. (2) docs/evidence/micro-focus.md (en/zh/ja) section "DIALECT MF/ANS85 before level 16 (T0420)" not written: T0435 claims docs/evidence/**; content = the Result above plus the search record (Wayback 404: sx40sp2, nx40, sx51, nx51ws01–04 rhcdirb7; errors/timeouts: nx51, nx51ws05, sx51ws01, nx60, nx60sp1, sx60; CDX prefix queries "Temporarily Offline"); also mark the mf-directives-13-15 section as found. Either release the claim to me or let T0435 add it. (3) MF_LEVELS granularity: SE 5.1 has COMP5-BYTE-ORDER and DPC-IN-SUBSCRIPT, but given directly at MF:12 they stay refused (level 12 also covers SE 4.0–5.0, which lack them); a separate MF:SX5.1 product would lift that. (4) I edited crates/cobaltite-interp/tests/micro_focus_dialects.rs (unclaimed by anyone) because the old refusal test contradicted the change.
- 2026-12-25 pm: also check PERFORM-TYPE ENTCOBOL/VSC2 values at level 12 and below (from T0401 report).
- 2026-12-25 pm: T0424 found REUZE Developer 6.0d (2009) directive book (reference/, rhcdirb0–bc, rhcdirb4 DOSVS, rhcdir4e levels 1–12): use it for the DIALECT lists of levels ≤ 12; levels 13–15 still without a book.
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:17 manual-researcher: started; lists found: NE 5.1 WP1 and SE 5.1 WP2 (docs.rocketsoftware.com rhcdirb0/b7, level 12) = REUZE 6.0d = ED 2.1 word for word; SE/NE 5.0 and NE 5.0 WS3 (Wayback rhcdirb0/b7) differ by NOAMODE, NOIBMCOMP5, no COMP5-BYTE-ORDER, no DPC-IN-SUBSCRIPT; cyadir SE 2.0.11 SP1 to 5.1 ja = old 66-item list (MF"11"), SE 2.0 adds NOAMODE; OC 4.1 has no DIALECT directive. progress 30 (research steps).
- 2026-12-25 05:27 manual-researcher: amc mirror has the help pages (rhcdirb0/b7/2p/4e/53/5h) of SE 4.0, 4.0 SP2, 5.0, 5.1: level-12 lists; cyadir of SE 4.0 SP2/5.0/5.1 (ja) is a stale copy of 2.2 SP1 (MF page ends at 11, default MF"10"). PERFORM-TYPE and RECMODE COB370/ENTCOBOL/VSC2 are on the level-12 pages (SE 4.0 to 5.1, NE 5.1 WP1, REUZE); levels <=11 have MF/OSVS/RM and F/V/OSVS. 44 pages saved to reference/micro-focus/other-books/t0420/ (README/SHA256SUMS rows held back: T0435 claims reference/**). progress 50 (research done; code next).
- 2026-12-25 05:30 manual-researcher: options.rs: DIALECT_LISTS_BEFORE_16 replaced by OldDialectBook {Se20, Se22, Se40To50, Se51} + MF_OLD_DIALECTS (full MF/ANS85 lists per book), old_dialect_book/old_dialect_list; DIALECT MF/ANS85 now set the book list at 11–15 (level 11 refused for NOAPOST / CURRENT-DATE"MMDDYYYY", NE3.0/3.1 refused: no book), refused at <=10 (no DIALECT in OC 4.1 cyadir). COMP5BYTEORDER"NATIVE" inside DIALECT at 12..=18; RECMODE/PERFORM-TYPE COB370 taken 12..; ENTCOBOL/VSC2/MVS/OS390/VSC21-24 refused <=11. New test micro_focus_dialects_before_16_rhcdirb7_rhcdirb0; micro_focus_levels and ..._hrcdrhcdirb0_bc updated.
- 2026-12-25 05:33 manual-researcher: crates/cobaltite-interp/tests/micro_focus_dialects.rs (unclaimed, outside claims; needed because the old refusal test asserted the opposite): dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0 replaces ..._refused_before_level_16_cyadir; recmode/perform_type COB370 tests extended to 12/SX4.0SP2/15 and level 11.
- 2026-12-25 05:36 manual-researcher: docs dialect-versions.md and compatibility/README.md (en/zh/ja): new behaviour, version-table rows NE4.0, SX4.0SP1, SX4.0SP2, 12, 13–15 now list "DIALECT sets (MF, ANS85)". docs/evidence/micro-focus.md NOT edited (claimed by running T0435); no link to it added.
- 2026-12-25 05:37 manual-researcher: nothing compiled yet; waiting for box. progress 80 (code + docs done; EC2 tests, commit and evidence section left).
- 2026-12-25 06:21 manual-researcher: EC2: cargo check --tests (rules, interp) 0 warnings; cobaltite-rules --lib micro_focus 30/30; cobaltite-interp --test micro_focus_dialects 8/8; manual_pages 3/3 (rerun after evidence docs 3/3). target/tmp and target/release removed.
- 2026-12-25 06:24 manual-researcher: claims shared per PM: reference/README.md row, 44 SHA256SUMS lines (pages themselves gitignored, stay local), docs/{,zh/,ja/}evidence/micro-focus.md section mf-dialect-before-16 appended; dialect-versions links to it. Commit 0a07e5729. progress 100.
- 2026-12-25 06:41 manual-researcher: review fixes in f0f8263b3. (1) RECMODE"VSC23" taken at <=11 (cyadir RECMODE Comments, checked in OC 4.1, SE 2.0, 2.2 SP1 text); messages say "F, V and OSVS, and VSC23 under Comments"; tests in options.rs (micro_focus_dialects_before_16_rhcdirb7_rhcdirb0) and interp recmode_cob370_up_to_2_3_hrcdrhcdir5h (VSC23 fixed length at MF:11, SX2.2, OC4.1). (2) PERFORM-TYPE messages: cyadir DIALECT tables set VSC2 and COB370, no page describes them. (3) compatibility rows cite rhcdirb7/rhcdirb0 (#mf-dialect-before-16), NE4.0/SX4.0SP1/13-15 marked inferred. (4) amc manuals.asp: NE 3.0 J (20 PDFs) and 4.0 J (16) have no directives book by title; guessed NE/books names 404; T0435 record linked; DIALECT_WITHOUT_BOOK_NE_3 names the search. Nits: old_dialect looked up once (expect in guard idiom); NOIBMCOMP5 "later WrapPack" claim replaced by what the pages show (all Copyright 2006, addition undated). EC2: check 0 warnings; rules lib micro_focus 30/30; interp micro_focus_dialects 8/8; manual_pages 3/3; target/tmp removed. (Box used without a fresh ec2.md line; run finished.)
- 2026-12-25 05:38 pm: waiting for box. Decision: reference/README.md, SHA256SUMS and docs/evidence/* are append-only shared files; T0420 adds its own README row, SHA256SUMS lines (scratchpad t0420-sha.txt) and evidence section in its commit when tests run; conflicts resolved at batch time. Same rule given to T0433.
- 2026-12-25 06:26 pm: 0a07e5729 checked; review dispatched.
- 2026-12-25 06:32 pm: review must-fix 1 + should-fix 2-4 + nits sent back to author (VSC23 accepted at <=11 per cyadir).
- 2026-12-25 06:42 pm: fixes 0a07e5729..f0f8263b3 verified (clean, trailer); re-review dispatched. Needs T0435 in the same batch (anchor).
- 2026-12-25 06:43 pm: re-review passed (EC2 tests were run by the author, Result); ready-to-merge.
- 2026-12-25 07:19 pm: merged in batch 249 (main 76f821b9c), moved to done.
