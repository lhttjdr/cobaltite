---
id: T0636
title: "Micro Focus: DIALECT\"MF\" / \"ROCKET\" drops COPYSEARCH, TRUNCINC, INC-FORMAT, NOPANVALET-INCLUDES-IN-COMMENTS, though its list does not set them"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 33
progress: 100
started: 2026-12-26 03:49
state: merged
worktree: ../koopa-rs-t0606-foldcopyname
branch: t0606-foldcopyname
depends: T0606, T0620, T0629
claims: crates/cobaltite-grammars/src/dialects.rs (the "MF" | "ROCKET" branch; same agent as T0606), its tests, the docs of the directives, docs/evidence/README.md (record of T0629)
commits: [e173e0a9f]
updated: 2026-12-26 04:36
---

## Brief

A copybook can come from the wrong folder: an earlier COPYSEARCH is lost at DIALECT"MF". Evidence, proposed tests with page IDs, and the search record ready to paste: tasks/T0629-*.md, Result. Keep the earlier value of all four. The same branch drops PREPROCESS (window1, prexml, basis) and MF-OO, which are not in the list either: read their own pages first, in the versions of reference/, and decide by the same rule.

## Time

- 2026-12-26 03:49 → 2026-12-26 03:58 grammar-engineer (9 min)
- 2026-12-26 03:58 → 2026-12-26 04:04 grammar-engineer (6 min; FLAG and ANS85, whole-branch check)
- 2026-12-26 04:07 → 2026-12-26 04:07 grammar-engineer (1 min; docs fix after the review)
- 2026-12-26 04:19 → 2026-12-26 04:36 grammar-engineer (17 min; EC2 run, fixes and commit of T0606, T0620, T0636 together)

## Log

- 2026-12-26 03:49 grammar-engineer: started; state of T0606 + T0620 saved first (scratchpad t0636/before-t0636.patch).
- 2026-12-26 03:58 grammar-engineer: pages read. HRCDRHCDIRB7 of all local editions 2.1 to 11.0, njl1742953110771_1 of 12.0 (docs-be, ED and VC) and rhcdirb7 of SE 4.0 to 5.1, NX 5.0, 5.1: no PREPROCESS and no MF-OO. HRCDRHCDIR56 of 2.1 to 11.0 (26 pages): default NOPREPROCESS, no DIALECT. MF-OO: cyadir of Object COBOL 4.1, 4.1.40, 4.2, no dependency on a dialect; no cyadir of Server Express has it. So both stay, by the same rule as the four of T0629.
- 2026-12-26 03:58 grammar-engineer: the MF | ROCKET branch keeps nine more fields; tests and docs written; self-check of the diff done; nothing compiled. Whole tree (T0606 + T0620 + T0636): C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0636/after-t0636.patch. blocked: needs EC2. Progress 70: code, tests, docs written; build, tests, commit left.
- 2026-12-26 04:04 grammar-engineer: FLAG, FLAGAS, FLAGSTD included at the PM's word. DIALECT"MF"/"ROCKET" and "ANS85" are now set from their lists by level (mf_dialect_words, ans85_dialect_words) in place of "everything but some fields". Patch refreshed (same path). Still nothing compiled.
- 2026-12-26 04:07 grammar-engineer: after the review PASS of the code: evidence/micro-focus.md (en/zh/ja) and two comments in dialects.rs say that ANS85 was read up to 11.0 and that 12.0 follows it, its page not read. Patch refreshed, same path.
- 2026-12-26 04:36 grammar-engineer: committed e173e0a9f (one commit for T0606, T0620, T0636: shared files, intermediate trees not tested). cargo check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java: 2617 passed, 2 failed (micro_focus_library_includes, basis_with_another_preprocessor_usr008: new cases of T0636 without a COPYEXT that finds .cpy; tests corrected, code unchanged), then parser dialects, basis, issues, diagrams 271/271; cli mq_mode, copybooks 13/13; rules manual_pages 3/3; golden full 3/3 (before the test-only correction). NIST not run: left to the batch. Diagram overview regenerated: no difference. Progress 100, state review.

## Whole-branch check (last round on this branch)

Every name of the list that WordDirectives knows, compared by script with the pages themselves:

| Page | MF / ROCKET | ANS85 |
| --- | --- | --- |
| cyadir of Server Express 2.0, 2.0.11 SP1, 2.2 SP1 (level 11; read by eye, ANS85 of 2.0.11 and 2.2 in part) | same | same; NOISO2000 there, no NOISO2002 |
| rhcdirb7, rhcdirb0 of Server Express 4.0 (level 12) | same | same, with COMS85 |
| HRCDRHCDIRB7, B0 of 2.1, 2.3 U2, 4.0 | same | same, with COMS85 |
| HRCDRHCDIRB7, B0 of 5.0, 11.0 | same | same, no COMS85 |
| njl1742953110771_1 of 12.0 | same (LANGLEVEL for MF) | page of 12.0 not read |

- COPYEXT, (NO)FOLDCOPYNAME, NOLIBRARIAN and NOPANVALET are on the pages and set in the second step of the branch; NOIBM-MS and NOPC1 are covered by NOMS.
- Level 11 differs: MF there has no NOLIBRARIAN, NOPANVALET, NOPROGID-COMMENT, NOENTCOBOL, NOOS390, COPYEXT, so earlier ones stay.
- Not touched by MF, as no list has them: MVS, ISO2002, BS2000, COPYPATH, COPYSEARCH, TRUNCINC, INC-FORMAT, PANVALET-INCLUDES-IN-COMMENTS, PREPROCESS, MF-OO, DOTNET/ILGEN/JVMGEN.
- Server Express 1.0 is the oldest list held: its MF list is that of 2.0; its ANS85 list is shorter (no ANS85, NOFLAG, NOFLAGAS, ...). Cobaltite has no version for it (MF:11 is Server Express 2.2), so nothing follows it.
- Level 10 and below, and Net Express 3.0/3.1: DIALECT is refused by the rules; the words follow the level 11 list.
- Pinned by dialect_mf_and_ans85_set_their_whole_lists_hrcdrhcdirb7_hrcdrhcdirb0 (every field set before, levels 11, 12, 16, 19, 20, 24 and none; and against the list of 11.0 in options.rs).

## Result

Committed e173e0a9f, tested on EC2 (numbers in the Log). An earlier COPYSEARCH, TRUNCINC, INC-FORMAT, PANVALET-INCLUDES-IN-COMMENTS, PREPROCESS (window1 with COLOR, PREXML, BASIS) and MF-OO stays after DIALECT"MF" and "ROCKET". FOLDCOPYNAME of T0606 stays right: the list has NOFOLDCOPYNAME, so it is reset. FLAG, FLAGAS and FLAGSTD are reset by both (new); DIALECT"ANS85" sets FLAGSTD"H C2 D2 S2 R O", NOPROGID-COMMENT and, up to 4.0, COMS85 (new).

- Code: crates/cobaltite-grammars/src/dialects.rs. No kg or spec change by this task.
- Tests: dialect_mf_leaves_what_its_list_does_not_name_hrcdrhcdirb7 (new, unit); cases added to copybooks_from_the_current_folder_of_the_compiler (issues.rs), micro_focus_library_includes, micro_focus_has_these_directives_only_by_a_directive, micro_focus_has_the_window_syntax_with_window1, micro_focus_versions_of_reserved_words (dialects.rs), basis_with_another_preprocessor_usr008 (basis.rs).
- Tests of the second round: dialect_mf_and_ans85_set_their_whole_lists_hrcdrhcdirb7_hrcdrhcdirb0 (new, unit); cases in the FLAG test by icons, flags_of_micro_focus_by_the_standard_of_1985 and communication_of_micro_focus (dialects.rs).
- Docs (en/zh/ja): compatibility/options.md, execution/communication.md, compatibility/option-effects.md, compatibility/sources.md, evidence/micro-focus.md, evidence/README.md. No doc said that DIALECT"MF" resets these. No cell of the version tables changes.

Left: NIST, in the batch.

## Notes for others
- 2026-12-26 03:49 pm: created from T0629; goes with batch 279.
- 2026-12-26 03:58 pm: scope + FLAG/FLAGAS/FLAGSTD and ANS85 by the same list; review after that.
- 2026-12-26 04:04 grammar-engineer: seen, not changed (outside this branch): the other entries of DIALECT_WORDS (OSVS, DOSVS, VSC21 to VSC24, COBOL370 to 372, ENTCOBOL, MVS, OS390, BS2000, ISO2002) leave out NOFLAGSTD and NOPROGID-COMMENT, and those of OSVS, DOSVS, VSC21, VSC22, BS2000 and ISO2002 NOCOMS85, all in the lists of 11.0 in options.rs; so an earlier FLAGSTD, PROGID-COMMENT or COMS85 stays after them.
- 2026-12-26 04:04 grammar-engineer: seen, not checked further: the readers of MFCOMMENT and SOURCEFORMAT in dialects.rs (micro_focus_dialect, four places) take the list of 11.0 at level 11 too, where the MF list of cyadir has no SOURCEFORMAT.
- 2026-12-26 04:04 pm: written incl. FLAG* and ANS85; review dispatched. Other dialects -> T0639.

## Review

- 2026-12-26 04:07 reviewer (read-only, nothing compiled; T0606 and T0620 fixes included): **MUST-FIX, one docs item; the code passes.**
  1. docs/evidence/micro-focus.md, zh and ja (section mf-dialect-mf-leaves, second bullet): "DIALECT"ANS85" (HRCDRHCDIRB0) has NOFLAG, NOFLAGAS and FLAGSTD ... in every edition". The ANS85 page of 12.0 was not read (own table above) and is not in reference/. Say: every edition read, up to 11.0; 12.0 follows 11.0 unread.
- Checked by script: the names WordDirectives knows on 32 HRCDRHCDIRB7 and 27 HRCDRHCDIRB0 pages (2.1 to 11.0) and rhcdirb7/b0 of REUZE 6.0d equal mf_dialect_words and ans85_dialect_words plus the second step; COMS85 in ANS85 only up to 4.0. Server Express 4.0 to 5.1 and level 11 against MF_OLD_DIALECTS in options.rs; cyadir of 2.2 SP1 itself read for ANS85. The MF page of 12.0 is not local: not checked.
- FLAGSTD of ANS85 reports only with FLAGAS"S" or "E" (HRCDRHCDIR3E, 3A), and the list has NOFLAGAS, so nothing new by itself or in the default configuration. New, and right by the page: DIALECT"ANS85" followed by FLAGAS"S".
- The inference is stated in all three languages. Repeated phrase, .ebnf paraphrases and two DIALECTs in a row: done.
- Doubts, not blocking: DIALECT"ANS85" FLAG"x" FLAGAS"S" now reports by FLAG and by FLAGSTD, of which HRCDRHCDIR3E says to use only one; no test has the pair.
- 2026-12-26 04:07 pm: code PASS, one docs sentence sent back; then ready for the EC2 round of batch 279.
- 2026-12-26 04:09 pm: ready for the EC2 round of batch 279.
- 2026-12-26 04:36 pm: e173e0a9f verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
