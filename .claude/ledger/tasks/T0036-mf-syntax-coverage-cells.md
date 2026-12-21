---
id: T0036
title: "MF: Syntax ✔ from the coverage of the diagram specs"
owner: grammar-engineer
state: ready-to-merge
priority: high
size: M
estimate_h: 1.2
actual_min: 31
progress: 100
started:
finished: 2026-12-22 04:30
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0036-mf-syntax-coverage
branch: t0036-mf-syntax-coverage
depends: [T0037]
claims:
  - crates/cobaltite-parser/tests/diagrams/**
  - docs/compatibility.md
evidence: []
commits: [c813a4374, db5ef01b5]
updated: 2026-12-22 04:38
---

## Brief

todo.md "Syntax of Micro Focus": all diagrams of 3.0–11.0 are transcribed; the coverage of these specs in the test output is to give the ✔ of the Syntax column, which stays ◐ until then. Make the tests report the coverage and update compatibility.md (en/zh/ja).

## Time

- 2026-12-22 03:53 → 03:55 reviewer (review)
- 2026-12-22 04:16 → 04:30 grammar-engineer (14 min)
- 2026-12-22 04:31 → 04:38 reviewer (7 min)
## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-22 03:55 reviewer: verdict CHANGES REQUESTED (c813a4374). Counting code is right (only '<spec level> accepted' outcomes; refused and check: excluded; before: levels excluded; pin compares (version, sentences, not_taken); no fn inserted; all 7 Books got coverage). Main: the known: ... accepted lines are deliberate, sourced decisions (OSVS/VSC2, PREPROCESS(BASIS), LIBRARIAN/PANVALET-gated syntax; drawing slips such as INSPECT without BY, RETURNING ellipsis), not grammar gaps; the legend 'else ◐', note 7 'does not yet take', todo 'stay ◐ until it takes them' and the ✔ rule (not taken = 0) ask the grammar to accept what the specs decide to refuse, so ✔ is unreachable and the todo item is not actionable. Minor: whole-diagram column and missing count not pinned though note says 'pins it'; the missing-image rule counts non-images (about:blank/javascript: of 9.0/10.0) so those never complete; the pin only adds failures on spec sentence edits (grammar changes already fail via known:), so T0102/T0103 must edit 3 docs per MF spec change. CJK spacing ok, en/zh/ja consistent.

- 2026-12-22 04:16 grammar-engineer: round 2 started from c813a4374 (PM decision: classify known: accepted lines into sourced decisions vs gaps)
- 2026-12-22 04:22 grammar-engineer: 719 known accepted lines, of which 453 are at levels of their own spec (the rest are before: levels, not in the coverage); grouped by reason into 45 reasons; classes: with OSVS 276, PREPROCESS(BASIS) 60, LIBRARIAN 5, PANVALET 5, slip 88, gap 19 (managed STRING/REWRITE of 3.0, headers of 5.0-7.0)
- 2026-12-22 04:24 grammar-engineer: diagrams.rs: Known.exception ((with D) checked by parsing after $SET D, (slip)); Coverage struct pinned per version (diagrams, with_gap, sentences, exceptions, gaps, missing); NOT_IMAGES excluded from missing. EC2 run: all 276 OSVS lines verified; the 70 BASIS/LIBRARIAN/PANVALET lines fail with the directive -> reclassified as gaps (note line in the 5 COMP specs)
- 2026-12-22 04:28 grammar-engineer: compatibility.md note 7 (en/zh/ja) table with Syntax mark (all ◐), Syntax after cells and legend back to their base meaning; todo.md lists the 3 gaps. EC2: diagrams 9/9 (overview current), manual_pages 2/2, check --workspace --tests 0 warnings. Commit db5ef01b5. progress 100 (all brief items done)
- 2026-12-22 04:38 reviewer: verdict APPROVED (db5ef01b5). Counts consistent: MF_COVERAGE = note 7 en/zh/ja (taken = sentences - exceptions - gaps, diagrams - with_gap, missing 1/3/6/0/0/1 matches lists/old.tsv after NOT_IMAGES); gap lines 70 (COMP01/03/10/11/12: 15+30+5+5+15) + 15 (F9CE37EA, 7FC564F6) + 4 (PDF330@5.0-7.0) = 89; per-version gaps 14+15 / 15 / 14+2 / 14 agree with todo.md. OSVS check not vacuous: runs for every `(with D)` exception (only parsed from ` accepted (`), $SET D goes through Dialect directives and %only(... OSVS) marks, skipped/water count as complaints, and the 70 BASIS/-INC/++INCLUDE lines did fail it. 16 slip groups spot-checked (INSPECT BY vs GUID-4651A6A5/8869DDAB, CONTENT OF vs GUID-924AD690, SET SIZE TO vs GUID-C49355E8, SET ellipsis vs GUID-CAD90412, OCCURS vs HRLHLHPDF333IMG, SET TO vs HRLHLHPDFC35IMG, START SIZE vs HRLHLHPDFC05, LENGTH OF, RETURNING, qualifiers, END FACTORY/STATIC, END PROGRAM): each names a correcting page. Earlier findings 1-3 fixed; 9 #[test] before and after, no fn inserted above a test. Doubts (no change needed for merge): PASSWORD reason (HRLHLHPDF206IMG@4.0-5.0.ebnf:8 etc.) says reserved only with OSVS/DOSVS/VSC2, but words/MF-VSC2.txt lacks PASSWORD and MF-ENTCOBOL/MVS/OS390 have it, and the cited rule "PASSWORD 句は注記になる" is about effect, not reservation; START SIZE "LIT1" (HRLHLHPDFC18IMG.ebnf:15) and END PROGRAM alone (HRLHLHPDZ113IMG.ebnf:10) are rule/harness cases filed as slips, which the doc bullet allows.

## Result
- Round 2, db5ef01b5 in t0036-mf-syntax-coverage (on c813a4374): known `accepted` lines at levels of their spec carry `(with OSVS)` (verified: the level takes the sentence after $SET OSVS) or `(slip)`; plain = gap. 453 lines: 276 with OSVS, 88 slips, 89 gaps.
- Gaps (todo.md): BASIS/DELETE/INSERT, -INC, ++INCLUDE not taken with PREPROCESS(BASIS)/LIBRARIAN/PANVALET either (14 sentences, 3.0 and 5.0-12.0); managed STRING/REWRITE of 3.0 (15, 3.0-4.0); data division without headers (2, 5.0-7.0). So every version is ◐ (gaps 14-29); none ✔.
- MF_COVERAGE now pins per version (diagrams, with_gap, sentences, exceptions, gaps, missing); missing excludes blankbtn/about:/javascript: rows (3.0:1, 4.0:3, 5.0:6, 8.0:1, others 0). Mark in note 7 table (Syntax column), Syntax after column restored.
- diagrams.rs restructuring for T0102: struct Known gained `exception`, new enum Exception, struct Coverage + const fn coverage, const NOT_IMAGES; Book.coverage is now &[(&str, Coverage)]; check() Done.taken is (sentences, exceptions, gaps) and runs the $SET check. Any spec edit that changes counts must update MF_COVERAGE and note 7 (en/zh/ja).
- Tests (EC2): -p cobaltite-parser --test diagrams 9/9 (overview_is_current ok, no regeneration), cobaltite-rules manual_pages 2/2, cargo check --workspace --tests 0 warnings.

## Notes for others
- 2026-12-22 03:52 grammar-engineer → PM/T0103: grammar changes that drop known: lines of MF specs now fail diagrams_of_micro_focus until MF_COVERAGE and compatibility.md note 7 + Syntax cells (en/zh/ja) are updated. Also: the specs have ~770 known 'MF:nn flagged' lines while Strict mode cells of 3.0-12.0 are ✔; may deserve the same measurement (not in this brief).
- 2026-12-22 PM: dispatched to grammar-engineer from origin/main 9dee63d7e; estimate 2.5 raw x grammar factor ~0.28 + review round = 1.2 h.

- From T0102 (tasks/T0102-mf-2x-lr-families.md): T0102 has an uncommitted diagrams.rs change in ../koopa-rs-t0102-mf-2x-lr-families and resumes after you; keep to your claims and note any diagrams.rs restructuring in your Result.
- 2026-12-22 PM: review changes requested. PM decision for the next round: a sourced `known:` decision is not a gap. Classify each of the 719 known: accepted lines as (a) documented decision — syntax accepted only under its directive (check it IS accepted with the directive, else it is a gap), or a slip in the drawing — or (b) real grammar gap. Pin counts of both per version; Syntax cell ✔ when (b)=0, with the count of sourced exceptions; ◐ with the gap otherwise. Also: pin or stop claiming the diagrams column; exclude non-image missing rows (about:blank, javascript:, blankbtn) from "complete"; keep the "Syntax after" column meaning (put the mark elsewhere if needed). Same rule applies to T0165.
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: re-review approved (04:38); ready-to-merge.
