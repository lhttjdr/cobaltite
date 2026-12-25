---
id: T0621
title: "MF DISPLAY/ACCEPT WITH: BOLD, BLINKING, UNDERLINED, COLOR, SCROLL taken as phrases though MF lacks them"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0621-mf-display-words
branch: t0621-mf-display-words
depends: T0564
claims: crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-parser/tests, docs strict-mode
---

## Brief

From the review of T0564 (doubt 3): these words have no MF mark after WITH, though lrpdf822 lacks them. With a data item BOLD, DISPLAY A WITH BLINK BOLD takes BOLD as a phrase, not as an operand: valid MF code misparsed. Check lrpdf822/lrpdf805 in each version, mark the phrases, test the sentence with and without a declared item, golden full, docs en/zh/ja if a claim changes.

## Time

## Log

- 2026-12-26 02:15 pm: created from the T0564 review.

## Result

## Notes for others
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0621-mf-display-words); estimate now 0.4 h.
