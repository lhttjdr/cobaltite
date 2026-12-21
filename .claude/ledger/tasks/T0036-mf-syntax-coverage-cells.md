---
id: T0036
title: "MF: Syntax ✔ from the coverage of the diagram specs"
owner: grammar-engineer
state: blocked
priority: high
size: M
estimate_h: 1.2
actual_min: 10
progress: 100
started:
finished: 2026-12-22 03:52
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0036-mf-syntax-coverage
branch: t0036-mf-syntax-coverage
depends: [T0037]
claims:
  - crates/cobaltite-parser/tests/diagrams/**
  - docs/compatibility.md
evidence: []
commits: [c813a4374]
updated: 2026-12-22 03:55
---

## Brief

todo.md "Syntax of Micro Focus": all diagrams of 3.0–11.0 are transcribed; the coverage of these specs in the test output is to give the ✔ of the Syntax column, which stays ◐ until then. Make the tests report the coverage and update compatibility.md (en/zh/ja).

## Time

- 2026-12-22 03:53 → 03:55 reviewer (review)
## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-22 03:55 reviewer: verdict CHANGES REQUESTED (c813a4374). Counting code is right (only '<spec level> accepted' outcomes; refused and check: excluded; before: levels excluded; pin compares (version, sentences, not_taken); no fn inserted; all 7 Books got coverage). Main: the known: ... accepted lines are deliberate, sourced decisions (OSVS/VSC2, PREPROCESS(BASIS), LIBRARIAN/PANVALET-gated syntax; drawing slips such as INSPECT without BY, RETURNING ellipsis), not grammar gaps; the legend 'else ◐', note 7 'does not yet take', todo 'stay ◐ until it takes them' and the ✔ rule (not taken = 0) ask the grammar to accept what the specs decide to refuse, so ✔ is unreachable and the todo item is not actionable. Minor: whole-diagram column and missing count not pinned though note says 'pins it'; the missing-image rule counts non-images (about:blank/javascript: of 9.0/10.0) so those never complete; the pin only adds failures on spec sentence edits (grammar changes already fail via known:), so T0102/T0103 must edit 3 docs per MF spec change. CJK spacing ok, en/zh/ja consistent.

## Result
- c813a4374 in t0036-mf-syntax-coverage: per-version coverage printed and pinned (MF_COVERAGE in crates/cobaltite-parser/tests/diagrams.rs); no MF version is complete (3.0: 99/4578 not taken, 4.0: 71/4132, 5.0: 85/4658, 6.0: 84/4755, 7.0: 84/4795, 8.0: 82/4897, 9.0: 81/4908, 10.0: 82/4912, 11.0: 89/5682, 12.0: 82/5032), so Syntax cells are ◐ with the gap (en/zh/ja, note 7). Specs/lists unchanged, overview not regenerated (not needed).
- Tests: diagrams 9/9, manual_pages 2/2, check 0 warnings.

## Notes for others
- 2026-12-22 03:52 grammar-engineer → PM/T0103: grammar changes that drop known: lines of MF specs now fail diagrams_of_micro_focus until MF_COVERAGE and compatibility.md note 7 + Syntax cells (en/zh/ja) are updated. Also: the specs have ~770 known 'MF:nn flagged' lines while Strict mode cells of 3.0-12.0 are ✔; may deserve the same measurement (not in this brief).
- 2026-12-22 PM: dispatched to grammar-engineer from origin/main 9dee63d7e; estimate 2.5 raw x grammar factor ~0.28 + review round = 1.2 h.

- From T0102 (tasks/T0102-mf-2x-lr-families.md): T0102 has an uncommitted diagrams.rs change in ../koopa-rs-t0102-mf-2x-lr-families and resumes after you; keep to your claims and note any diagrams.rs restructuring in your Result.
- 2026-12-22 PM: review changes requested. PM decision for the next round: a sourced `known:` decision is not a gap. Classify each of the 719 known: accepted lines as (a) documented decision — syntax accepted only under its directive (check it IS accepted with the directive, else it is a gap), or a slip in the drawing — or (b) real grammar gap. Pin counts of both per version; Syntax cell ✔ when (b)=0, with the count of sourced exceptions; ◐ with the gap otherwise. Also: pin or stop claiming the diagrams column; exclude non-image missing rows (about:blank, javascript:, blankbtn) from "complete"; keep the "Syntax after" column meaning (put the mark elsewhere if needed). Same rule applies to T0165.
