---
id: T0620
title: "Fujitsu ACCEPT format 2: phrases in any order"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.4
actual_min: 2
progress: 100
state: merged
worktree: ../koopa-rs-t0606-foldcopyname
branch: t0606-foldcopyname
depends: T0564
claims: crates/cobaltite-grammars/kg/Cobol.kg (acceptStatement), crates/cobaltite-parser/tests (after T0619, from its tip)
started: 2026-12-26 03:33
commits: [e173e0a9f]
updated: 2026-12-26 04:36
---

## Brief

Fujitsu NetCOBOL V12.2 p. 493 allows the phrases of ACCEPT format 2 in any order; the grammar allows that only for MF and RM (seen in T0564). Check the page (and DISPLAY beside it), fix the rule and the spec, tests naming the page, diagram overview, golden full, docs en/zh/ja.

## Time

- 2026-12-26 03:33 → 2026-12-26 03:34 grammar-engineer (1 min)
- 2026-12-26 03:39 → 2026-12-26 03:40 grammar-engineer (1 min; with the T0606 test lines)

## Log

- 2026-12-26 02:05 pm: created from the T0564 report.
- 2026-12-26 03:33 grammar-engineer: started. Read in the PDFs: rule 3 of format 2, "Words and clauses following identifier-1 can be specified in any order", ACCEPT p. 493 and DISPLAY p. 496 of V12.2; V10.2 pp. 471/473, V10.5 pp. 473/475, V11.0 pp. 498/500, V11.1 pp. 492/495. So all versions, no version mark. DISPLAY already took any order.
- 2026-12-26 03:34 grammar-engineer: Cobol.kg: FUJITSU added to the any-order loop of acceptScreenFormat, without UNIT there; specs lr491a and lr494b (3 files each) write the phrases as a list in any order; new test fujitsu_screen_phrases_in_any_order_p493_p496 (24 orders of ACCEPT and DISPLAY, 5 versions). By hand: no FLAG lines (the Fujitsu book has none), its coverage is not pinned, no pinned count moves. Both tasks saved: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0606-t0620.patch. blocked: needs EC2. Progress 65: code, specs, test and docs written; build, tests, overview and commit left.
- 2026-12-26 03:40 grammar-engineer: review fixes. strict-mode.md (en/zh/ja) says that a phrase written twice is not reported, and what run does; strict half pinned in fujitsu_screen_phrases_in_any_order_p493_p496 (FUJITSU:10.2, FUJITSU, MF, RM). Run half: no test had it, so new interp test a_second_position_is_refused (screens.rs). With the rules of Fujitsu alone the place screens.rs:555 is not reached: FUJITSU-run.toml knows no run rules, so every program is refused first; the test and the docs say so, and reach :555 with the run rules of Micro Focus filled in. The V10.2/V10.5 specs paraphrase the rule. Cobol.kg names T0630 for UNIT. Nothing compiled. Patch updated.
- 2026-12-26 04:36 grammar-engineer: committed e173e0a9f (one commit for T0606, T0620, T0636: shared files, intermediate trees not tested). cargo check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java: 2617 passed, 2 failed (micro_focus_library_includes, basis_with_another_preprocessor_usr008: new cases of T0636 without a COPYEXT that finds .cpy; tests corrected, code unchanged), then parser dialects, basis, issues, diagrams 271/271; cli mq_mode, copybooks 13/13; rules manual_pages 3/3; golden full 3/3 (before the test-only correction). NIST not run: left to the batch. Diagram overview regenerated: no difference. Progress 100, state review. Time of this session is in T0636.

## Result

Committed e173e0a9f, tested on EC2 (numbers in the Log). Changed: `crates/cobaltite-grammars/kg/Cobol.kg` (acceptScreenFormat), `crates/cobaltite-parser/tests/diagrams/fujitsu/lr491a*.ebnf` and `lr494b*.ebnf`, `crates/cobaltite-parser/tests/dialects.rs`, `crates/cobaltite-interp/tests/screens.rs`, `docs/{,zh/,ja/}dialects/compatibility-notes/strict-mode.md`. The diagram overview was regenerated: no difference. No cell of the version tables changes.

Known limit: the loop does not count, so strict mode no longer reports a phrase written twice in Fujitsu ACCEPT (`AT 0101 AT 0202`), as already for MF and RM and in DISPLAY.

Left: NIST, in the batch.

## Notes for others
- 2026-12-26 03:34 grammar-engineer: seen, not changed: strict mode of Fujitsu takes UNIT right after the item in ACCEPT and in DISPLAY, though neither format has it (pp. 491 to 495 of V12.2).
- 2026-12-26 03:28 pm: dispatched (t0606-foldcopyname), code first without the box; estimate 0.4 h.
- 2026-12-26 03:35 pm: review of the uncommitted work dispatched.
- 2026-12-26 03:39 rules-reviewer (logged by pm): uncommitted work MUST-FIX (docs only): strict-mode.md en:220 zh/ja:222 does not state that a repeated phrase is no longer reported. Two .ebnf quotes to paraphrase. Sent back; no further review if the run is green.
- 2026-12-26 03:40 pm: review points addressed, seen in the tree; ready for the EC2 round of batch 279 (regenerate the overview first).
- 2026-12-26 04:36 pm: e173e0a9f verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
