---
id: T0485
title: "MF syntax refused at 3.0-8.0 and level 16, in Cobol.kg (T0464-c)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 0
progress: 80
state: running
worktree: ../koopa-rs-t0485-mf-grammar-t04850
branch: t0485-mf-grammar-t04850
depends: T0463
started: 2026-12-25 14:46
updated: 2026-12-25 15:23
claims: crates/cobaltite-grammars/kg/Cobol.kg, diagrams.rs, mf specs
---

## Brief

Subtask T04850 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time
- 2026-12-25 14:46 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 14:49 grammar-engineer: started; read T0464 split (row c) and T0486 Result/notes.
- 2026-12-25 15:10 grammar-engineer: grammar and specs done. STRING without DELIMITED MF<20 -> MF<18 (GUID-F9CE37EA: 2.3 is level 18); REWRITE of a collection FROM a literal (%at KEY) from 18, record REWRITE keeps MF<20; both data-division headers left out at 20-21 only after a present identification division (headlessDataDivision; first try inside dataDivision made phantom programs after errors, lifting `body` to a top-level helper broke 20 ACU DISPLAY SCREEN sentences, bisected: own where-body now); EXIT ITERATOR template without YIELDING; OPERATOR-ID MF<2.3U1 dropped; 7 specs re-dated to 2.1 by ED21, 8 @2.x specs deleted, HRLHLHPDFC49IMG@2.2-2.2U2 -> @2.1-2.2U2; 8.0 missing image fetched (a flowchart: not-syntax). diagrams: coverage gaps 0 at 3.0-12.0, 6.0/7.0/8.0 complete; strict MF:19 530/181/76 (17 native STRING sentences sourced at 18,19). dialects 162/162. progress 55 (grammar, specs, tests done; docs, overview, golden left).
- 2026-12-25 15:23 grammar-engineer: docs en/zh/ja (compat notes 4 and 7, strict-mode, diagrams, evidence micro-focus, todo items removed, reference README row + SHA256SUMS), overview regenerated (6 pages). diagrams 10/10, dialects 162/162, manual_pages 3/3, check 0 warnings. Golden full first run: 461 diffs, cause: the label identificationDivision in the restructured programDefinition took env and data divisions as children (labels bind to the rest of the sequence); wrapped in parentheses, rerunning. progress 80.

## Result

## Notes for others
- 2026-12-25 12:17 pm: added from T0486 (Result/Notes): PM accepted the amc ED21 bundle as 2.1 evidence (only ED21; ED22U1/ED22U2/ED23 stay excluded per T0102). Re-date OPERATORIDEXT2010IMG, ITERATORID2010IMG, GUID-451A097C, GUID-BA83AAC3, HRLHLHDEBU04IMG, HRLHLHOOXT01IMG, HRLHLHPDFC48IMG to 2.1 (drop their @2.1 specs), HRLHLHPDFC49IMG@2.2-2.2U2 takes 2.1; drop MF<2.3U1 on B-NOT/B-LEFT/B-RIGHT in Cobol.kg; update micro_focus_2_3_updates_by_product (tests/dialects.rs). Record the decision and its basis in docs/evidence (en/zh/ja). Estimate +1.5 h.
- 2026-12-25 12:19 pm: from T0486 review: when re-dating by ED21 also update the "pending / amc copies do not date" wording in docs/evidence (en/zh/ja), reference/README row and todo.md; ENUMID2010IMG spec claims icons NET JVM from 2.1 while the old ja 2.1/2.2 icon line showed only NET; add a note.
- 2026-12-25 12:37 pm: from T0482: HRLHLHPDF901IMG at MF:16-18 is a known gap (ja 2.x pages draw lrpdf901 without the mnemonic-name); if the ED21 English HRLHLHPDF901IMG-low.gif can be fetched from amc ED21 (now accepted), re-date it and remove that known line.
- 2026-12-25 12:40 pm: correction: the HRLHLHPDF901IMG 16-18 line is being made "flagged (sourced)" in T0482 (en 2.1 HRLHLHPDF902 text); no action for T0485.
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
