---
id: T0485
title: "MF syntax refused at 3.0-8.0 and level 16, in Cobol.kg (T0464-c)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 0
progress: 55
state: running
worktree: ../koopa-rs-t0485-mf-grammar-t04850
branch: t0485-mf-grammar-t04850
depends: T0463
started: 2026-12-25 14:46
updated: 2026-12-25 15:10
claims: crates/cobaltite-grammars/kg/Cobol.kg, diagrams.rs, mf specs
---

## Brief

Subtask T04850 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time
- 2026-12-25 14:46 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 14:49 grammar-engineer: started; read T0464 split (row c) and T0486 Result/notes.

## Result

## Notes for others
- 2026-12-25 12:17 pm: added from T0486 (Result/Notes): PM accepted the amc ED21 bundle as 2.1 evidence (only ED21; ED22U1/ED22U2/ED23 stay excluded per T0102). Re-date OPERATORIDEXT2010IMG, ITERATORID2010IMG, GUID-451A097C, GUID-BA83AAC3, HRLHLHDEBU04IMG, HRLHLHOOXT01IMG, HRLHLHPDFC48IMG to 2.1 (drop their @2.1 specs), HRLHLHPDFC49IMG@2.2-2.2U2 takes 2.1; drop MF<2.3U1 on B-NOT/B-LEFT/B-RIGHT in Cobol.kg; update micro_focus_2_3_updates_by_product (tests/dialects.rs). Record the decision and its basis in docs/evidence (en/zh/ja). Estimate +1.5 h.
- 2026-12-25 12:19 pm: from T0486 review: when re-dating by ED21 also update the "pending / amc copies do not date" wording in docs/evidence (en/zh/ja), reference/README row and todo.md; ENUMID2010IMG spec claims icons NET JVM from 2.1 while the old ja 2.1/2.2 icon line showed only NET; add a note.
- 2026-12-25 12:37 pm: from T0482: HRLHLHPDF901IMG at MF:16-18 is a known gap (ja 2.x pages draw lrpdf901 without the mnemonic-name); if the ED21 English HRLHLHPDF901IMG-low.gif can be fetched from amc ED21 (now accepted), re-date it and remove that known line.
- 2026-12-25 12:40 pm: correction: the HRLHLHPDF901IMG 16-18 line is being made "flagged (sourced)" in T0482 (en 2.1 HRLHLHPDF902 text); no action for T0485.
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
