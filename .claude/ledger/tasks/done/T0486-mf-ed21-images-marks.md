---
id: T0486
title: "Fetch 19 missing English ED 2.1 images; drop MF<16..18 marks they disprove (T0464-d)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 31
progress: 100
state: merged
worktree: ../koopa-rs-t0486-mf-ed21-images-marks
branch: t0486-mf-ed21-images-marks
depends: 
commits: 010047024 776513d2b
claims: reference/micro-focus (ED 2.1 en images), crates/cobaltite-parser/tests/diagrams/mf specs, diagrams.rs counts
---

## Brief

Subtask T04860 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-25 11:51 → 12:17 grammar-engineer (26 min)
- 2026-12-25 review fixes grammar-engineer (5 min)

## Log

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-25 12:09 fetch: Wayback has only ENUMID2010IMG (capture 20130614123505, bytes of 3.0); the other 17 names: CDX per URL and availability API empty, prefix/filtered CDX 503 "Temporarily Offline", 14 other infocenter IDs empty. amc ED21/ED22/ED22U1 serve all 18 (same bytes in the three); stored in reference/micro-focus/enterprise-developer-2.1-en, README row + 18 SHA256SUMS lines.
- 2026-12-25 12:09 calibration: of the 140 Wayback-captured English 2.1 pictures, amc ED21 serves 139 with the same bytes; INTERFACEID2010IMG differs (amc ED21 = older Japanese 2.1-2.2U2 bytes, Wayback = 3.0 bytes). PM decision 2026-12-22 (T0102) forbids dating by amc-served bytes, so only ENUMID is applied; the rest goes to the PM as a proposal (Result).
- 2026-12-25 12:09 specs: ENUMID2010IMG 2.2U2-12.0 -> 2.1-12.0, 8 known lines dropped, ENUMID2010IMG@2.1-2.2U1 deleted; # note on GUID-4336DCA4@2.1-2.3 (English 2.1 HRLHLHPDF323IMG has no UNBOUNDED: mark MF<19 stands).
- 2026-12-25 12:15 tests (EC2, uploaded tree = the commit): diagrams 10/10 (MF_STRICT checks -6 at MF:19, 20, 21, 22, MF; exceptions and gaps unchanged), manual_pages 3/3, overview rewritten (860 specs; only syntax-diagrams.md and mf.md x3 change), cargo check --workspace --tests 0 warnings. Commit 010047024. target/tmp and target/release removed.

- 2026-12-25 review fixes, commit 776513d2b: SHA256SUMS:19321 has the new sources.tsv hash (sha256sum -c OK, as are the 18 new lines); the note of ITERATORID2010IMG@2.1-2.2U1 points at CLASSIDID2010IMG@3.0-4.0; evidence en/zh/ja: the 16 names are those T0103 had not fetched. Only a note: line and docs changed, so no EC2 run. The ED21 re-dating (PM accepted it 12:17) is left to T0485.

## Result

- Wayback: only ENUMID2010IMG captured (bytes of 3.0). ENUMID2010IMG names 2.1-12.0, ENUMID2010IMG@2.1-2.2U1 deleted, 8 known lines dropped; 6 strict checks fewer at MF:19-22 and MF (MF_STRICT; compatibility note 4 en/zh/ja, with a bullet saying why).
- 17 more English 2.1 pictures stored from amc ED21 (README row, 18 SHA256SUMS lines in total); not used to date (PM decision 2026-12-22, T0102). Evidence: docs/{,zh/,ja/}evidence/micro-focus.md; the todo.md sub-item rewritten.
- Proposal for the PM (needs a decision): the ED21 bundle kept the English build in 139 of the 140 pictures checked against the Wayback Machine; the one difference (INTERFACEID2010IMG) is older there, not 3.0; the 3.0-file cases behind the decision are in ED22U1, ED22U2 and ED23 only. If ED21 is accepted: OPERATORIDEXT2010IMG, ITERATORID2010IMG, GUID-451A097C, GUID-BA83AAC3, HRLHLHDEBU04IMG, HRLHLHOOXT01IMG, HRLHLHPDFC48IMG name 2.1 (their @2.1 specs go), HRLHLHPDFC49IMG@2.2-2.2U2 takes 2.1 (@2.1 goes), and Cobol.kg drops MF<2.3U1 on OPERATOR-ID B-NOT, B-LEFT, B-RIGHT (plus tests/dialects.rs micro_focus_2_3_updates_by_product). About 1.5 h.
- UNBOUNDED MF<19 stands (the amc copy of the English HRLHLHPDF323IMG has none). GUID-08D4E27F (EXIT ITERATOR) has the 3.0 and 5.0 bytes in ED21: input for the EXIT ITERATOR item of T0485. SOLARHRLHLHPDF810IMG (CALL, named by HRLHLHPDF804) is on ED21 (the evidence had 404 for HRLHLHPDF810IMG); stored, not transcribed.

## Notes for others
- 2026-12-25 11:51 pm: dispatched (high).
- 2026-12-25 12:17 T0486 to T0485 (Cobol.kg, not edited here): (1) enumIdParagraph keeps `%except(MF>=18)` PARTIAL/FINAL/ABSTRACT and CUSTOM-ATTRIBUTE for 16-17, now drawn only by the Japanese lhpdfx15 of 2.1-2.2U1 and by no spec: keep with that source in the comment, or remove; its comment (Cobol.kg:843-848) cites the deleted ENUMID2010IMG@2.1-2.2U1. (2) If the PM accepts the ED21 amc pictures: drop `%except(MF<2.3U1)` on OPERATOR-ID B-NOT/B-LEFT/B-RIGHT (Cobol.kg:932-941) and adjust tests/dialects.rs micro_focus_2_3_updates_by_product.
- 2026-12-25 12:17 pm: 010047024 verified; review dispatched. PM decision on ED21: accepted as 2.1 evidence (139/140 Wayback captures byte-equal; the one differing is older, not 3.0; the 2026-12-22 T0102 cases are all ED22U1/ED22U2/ED23, which stay excluded). Re-dating the 7 images + Cobol.kg B-NOT/B-LEFT/B-RIGHT -> T0485 (Cobol.kg after T0463). ENUM-ID branch at 16-17 kept on the Japanese 2.1-2.2U1 page (a vendor manual).
- 2026-12-25 12:19 pm: review must-fix: SHA256SUMS:19321 stale hash of ed-2.1-en/sources.tsv; minor: ITERATORID2010IMG@2.1-2.2U1.ebnf:12 points to deleted spec. Sent back to author.
- 2026-12-25 12:20 pm: 776513d2b verified (hash line present); reviewer had said pass after these fixes; ready-to-merge.
- 2026-12-25 12:55 pm: merged in batch 257 (main d2e1916dd).
