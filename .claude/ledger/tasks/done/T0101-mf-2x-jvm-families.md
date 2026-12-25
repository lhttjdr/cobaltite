---
id: T0101
title: "MF 2.1–2.3: the remaining 18 JVM families (2.x images differ from 3.0, or other/no image)"
owner: grammar-engineer
state: merged
priority: high
size: L
estimate_h: 4
actual_min: 85
progress: 100
started: 2026-12-22 01:27
finished: 2026-12-22 02:31
worktree: ../koopa-rs-t0101-mf-2x-jvm
branch: t0101-mf-2x-jvm
depends: [T0037]
claims: [crates/cobaltite-parser/tests/diagrams (MF JVM specs), diagrams.rs comments, docs/{,zh/,ja/}evidence.md (T0037 section), docs/{,zh/,ja}/syntax-diagrams*]
  - crates/cobaltite-parser/tests/diagrams/mf/** (JVM families)
  - docs/{,zh/,ja/}evidence.md: T0037 section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: [fbdabe4e5, 48b0b0b0d]
updated: 2026-12-22 02:54
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 17 JVM families whose 2.x images differ from 3.0 and 29 whose pages show another image or none (counts from T0037): give each its 2.x versions or a reasoned before:, with page sources. Missing Wayback captures: record in evidence.md. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

### PM additions (2026-12-21 23:57): from the T0037 review (tasks/T0037-mf-2x-partial.md, Notes for others)

Also fix in this task: (a) evidence.md en/zh/ja: say that "what 2.1 has, 2.2 to 2.3 keep" is inferred (the Japanese 2.2–2.3 pictures lag the English); (b) stale comments in crates/cobaltite-parser/tests/diagrams.rs lines ~78–79 and the doc comment of `carry_known`; (c) evidence.md: 67 + 17 + 29 = 113 of 85 families — say the groups overlap; (d) the EXTENSION known line can cite the English 2.1 page HRLHLHPDFX11. Claims add: docs/{,zh/,ja/}evidence.md (T0037 section), diagrams.rs comments.

## Time
- 2026-12-22 01:27 → 02:31 grammar-engineer (64 min)
- 2026-12-22 02:33 → 02:54 grammar-engineer (21 min, reference copy + review fixes)
- 2026-12-22 02:32 → 02:39 reviewer (7 min)

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

- 2026-12-22 01:28 grammar-engineer: started; reading T0037 state, diagrams.rs, mf JVM specs

- 2026-12-22 02:10 grammar-engineer: fetched the 42 JVM pages of ED21..ED23 and VC30 (amc) and hashed the images: 17 families with other bytes in 2.1-2.2U2, 11 with no page in some 2.x, 14+3 on the expression page GUID-CF8F85BD which 2.x does not draw; Wayback CDX of the ED infocenter (16075 GUID captures) has none of the 42 pages or 85 images. Specs written: 15 @2.x transcriptions, 3 version extensions, 21 before: lines (sources: managed pages of ED21, English 2.1 LR, Cumulative Changes VC for VS 10.0 pp. 57,71,79,84,88,91). Progress 45% (research + specs done; tests, PARTIAL_OPEN, docs open). EC2 test next.

- 2026-12-22 02:24 grammar-engineer: diagrams 9/9 green on EC2 after round 2 (names in @specs so sentences compare, 21 known lines dated by Cumulative Changes pp. 79,84,95 and 2.1 pages HRLHLHPDFX06, GUID-AD6B1202, GUID-A564417D, GUID-05E825F2, GUID-461206A0; 6 families added to PARTIAL_OPEN: 123C80FB 129A6E5F 7FC564F6 81641E74 C13D0E12 DFCD0020, outside my claims but T0103 only planned). Overview regenerated. Docs: evidence.md en/zh/ja (inferred 2.2-2.3, overlap of groups, JVM results, Wayback CDX), todo.md MF strict bullets, diagrams.rs comments (b), EXTENSION known line cites HRLHLHPDFX11 (d). Progress 75% (specs+docs done; full test run and commit left).
- 2026-12-22 02:31 grammar-engineer: commit fbdabe4e5 on t0101-mf-2x-jvm, green on EC2: all 16 result lines of -p cobaltite-parser (diagrams 9, dialects 120, issues 68, micro_focus 19, ...), semantics+interp 41 binaries 934 tests 0 FAILED, GOLDEN=full golden 3/3 (release), nist 4/4, manual_pages 2/2, check --workspace --tests 0 warnings; overview regenerated (842 specs). Progress 100% (brief: 46 families + PM additions a-d done). Size: L/4 h estimate, actual 64 min.

- 2026-12-22 02:39 reviewer: verdict ready to merge, no bug. Checked fbdabe4e5 against reference/micro-focus (2.1-ja, 2.2-u1/u2-ja-managed, 2.1-en, VC for VS 10.0 Cumulative Changes): 16 families of other bytes confirmed by SHA-256 (2.3 copies still missing for 6), 8 @2.x transcriptions match their images, pp. 71/79/84/88/91/95 say what the lines claim, HRLHLHPDF212 and HRLHLHPDFX11 confirmed; zh/ja match en, spacing ok; compatibility.md rightly unchanged (2.x stays partial). Minor: GUID-9DC35258 before: cites p. 57 for AS IF, which is on p. 58; PARTIAL_OPEN not sorted (7FC564F6, C13D0E12). Not in claims, stale now: docs/{,zh/,ja/}compatibility-notes.md ~717 (21 families) and ~720 (says the JVM reference of 2.x is not checked) -> T0102. Doubts: HRLHLHPDFX06 does not say method-name-1 may be NEW (inferred); INSPECT before: names no 2.1 LR page id; the 2.1 example pages cited (GUID-03C3FE69, 51037C67, ...) not yet in reference/ (T0104).

- 2026-12-22 02:54 grammar-engineer: review fixes committed 48b0b0b0d (AS IF p. 58; PARTIAL_OPEN sorted; PUBLIC known line labelled an inference; evidence.md en/zh/ja and todo.md point to the reference/ folders of 3bddf27af). EC2: diagrams 9/9, check -p cobaltite-parser --tests 0 warnings; manual_pages not rerun (no page ID changed). Compared my copies with T0104: 2.2-2.3 all byte-equal (91, 105, 105, 108), 2.1 96 equal and 79 extra pages only in mine (the managed pages of 2.1 cited by before: lines).

## Result

Commit fbdabe4e5 (branch t0101-mf-2x-jvm). 85 JVM families: the 18 without 2.x and the 2.x gaps of the 17+29 groups now have versions, @2.x specs or before:, each with a page source in the spec.
- 17 with other bytes in 2.1-2.2U2: UNSTRING (2.2U1-2.2U2) and the statement list (2.1-2.2U2) name 2.x in the 3.0 spec (same syntax); 15 transcribed as @2.1-2.2U2 (STRING @2.2U1-2.2U2). 21 known lines where the Cumulative Changes of VC for VS 10.0 date syntax earlier than the lagging Japanese pictures (pp. 79, 84, 95) or other 2.1 pages have it.
- 6 families into PARTIAL_OPEN (123C80FB, 129A6E5F, 7FC564F6, 81641E74, C13D0E12, DFCD0020): later syntax with no earlier date; needs grammar marks for 16-17 (T0103). 27 entries now.
- 29 no page/other image: before: accepted (INSPECT x5, STRING, UNSTRING, 10 expressions) or flagged (method-signature, ATTRIBUTE-ID x2, CONTAINS, [ : ] ref-mod, PROP of NEW and chained constructor); ASSEMBLY-ATTRIBUTES names 2.1-2.2 by the English text HRLHLHPDF212.
- PM additions: (a) evidence.md says 2.2-2.3 is inferred; (b) diagrams.rs comments; (c) groups overlap; (d) EXTENSION known line cites HRLHLHPDFX11.
- Wayback: CDX of the ED infocenter GUID prefix (16075 captures) has none of the 42 managed pages or 85 images; a filtered query answered 503. Recorded in evidence.md.
- Docs: evidence.md en/zh/ja (T0037 section), todo.md MF strict bullets, syntax-diagrams regenerated. compatibility.md unchanged (2.x stays partial).
- Note: before: lines on specs whose versions before 3.0 are all partial check nothing yet; they apply when 2.x leaves partial.

## Notes for others
- T0103 (PARTIAL_OPEN): six JVM families were added (diagrams.rs PARTIAL_OPEN, now 27), outside my claims as T0103 was only planned: their later syntax at levels 16 and 17 (collection READ/WRITE/REWRITE/DELETE with literal keys, INVALID KEY, end markers; constructor statements without a PROCEDURE DIVISION header; level 78 field without type-specifier). 2.3 shares level 18, so only 16-17 need marks. Details: docs/evidence.md, managed-reference bullet.
- T0102 (compatibility-notes.md micro-focus-2x, en/zh/ja ~line 717): the PARTIAL_OPEN count is now 27 (21 + 6 JVM families).
- T0104 (reference/): my copies in reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja-managed and visual-cobol-3.0-ja-managed (each with sources.tsv; gitignored) are byte-equal to yours where both exist. Not in yours: 79 managed pages of ED21 cited by before: lines (e.g. GUID-03C3FE69, GUID-ED0FD1A6, GUID-0B5DAAAF, GUID-2C7EB37A, GUID-284420F8, GUID-AD6B1202, GUID-51037C67, GUID-A682E979, GUID-F9751434) in enterprise-developer-2.1-ja-managed, and the VC30 pages and images. They need README rows and SHA256SUMS lines; the duplicate -managed folders of 2.2-2.3 can be deleted.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
