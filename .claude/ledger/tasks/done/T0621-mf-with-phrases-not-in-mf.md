---
id: T0621
title: "MF DISPLAY/ACCEPT WITH: BOLD, BLINKING, UNDERLINED, COLOR, SCROLL taken as phrases though MF lacks them"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 10
progress: 100
state: merged
worktree: ../koopa-rs-t0621-mf-display-words
branch: t0621-mf-display-words
depends: T0564
commits: d81d891e7
claims: crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-parser/tests, docs strict-mode
---

## Brief

From the review of T0564 (doubt 3): these words have no MF mark after WITH, though lrpdf822 lacks them. With a data item BOLD, DISPLAY A WITH BLINK BOLD takes BOLD as a phrase, not as an operand: valid MF code misparsed. Check lrpdf822/lrpdf805 in each version, mark the phrases, test the sentence with and without a declared item, golden full, docs en/zh/ja if a claim changes.

## Time
- 2026-12-26 02:42 → 2026-12-26 02:52 grammar-engineer (10 min)

## Log

- 2026-12-26 02:43 grammar-engineer: started; box is running.
- 2026-12-26 02:15 pm: created from the T0564 review.
- 2026-12-26 02:52 grammar-engineer: words marked %except(MF) (boldPhrase, blinkPhrase, linePhrase, colorPhrase, scrollPhrase); pages: lrpdf822/805 2.1-3.0, HRLHLHPDF822IMG/805IMG 4.0-11.0, NE 3.0/4.0 J books, RM chapter U915/U916, tables column ACU only; SX 5.1 WP2 lhpdf80d names BOLD in rules of an undrawn format 4 (ACU windows). -p parser green (new test over all versions); full batch running. progress 80 (code, test, docs of 5 steps).

- 2026-12-26 03:13 grammar-engineer: full batch on the tree of d81d891e7 green, see Result.

## Result

- d81d891e7: BOLD, BLINKING, UNDERLINED, COLOR and SCROLL are no phrases after WITH for Micro Focus; test micro_focus_words_which_are_no_phrases_after_with_hrlhlhpdf80d; strict-mode.md en/zh/ja.
- Tests: check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java, cli mq_mode, rules manual_pages 2621 passed, 0 failed, 6 ignored; golden full 3/3 (cobol85 510/510, pp 459/459); NIST sample 5/5.
- No spec changed, so no overview.
- Left: PROTECTED after WITH is still taken for MF though the drawings lack it (reserved from MF3, so no item is misparsed). lhpdf80d of Server Express 5.1 WP2 names BOLD only in rules of a format 4 it does not draw.

## Notes for others
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0621-mf-display-words); estimate now 0.4 h.
- 2026-12-26 03:06 pm: d81d891e7 seen; review dispatched for batch 278.
- 2026-12-26 03:10 rules-reviewer: d81d891e7 PASS. Doubts: UNDERLINED/BLINKING reported as "line phrase"/"blink phrase"; comment says 4.0 to 11.0, specs also cover 12.0. Author's full-batch numbers (golden full, semantics, interp) are not in Result yet.
- 2026-12-26 04:30 pm: bafb4c2b1 verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
