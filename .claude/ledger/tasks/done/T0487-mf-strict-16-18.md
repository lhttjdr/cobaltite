---
id: T0487
title: "MF strict gaps at levels 16-18 (T0464-e)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 38
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: T0485, T0486
claims: Cobol.kg, diagrams.rs, mf specs
---

## Brief

Subtask T04870 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-27 04:26 → 04:43 grammar-engineer (17 min)
- 2026-12-27 04:05 → 04:25 grammar-engineer (21 min)

## Log

- 2026-12-27 04:43 grammar-engineer: review points 1 to 3 done; committed a82af35a5 on t0487-mf-gaps. EC2, on the committed tree: parser and grammars, manual_pages, semantics, interp all ok (102 test binaries ok, none failed), golden full 0 differ (cobol85 510/510, cobol85_pp 459/459), check without warnings, overview regenerated. NIST not run (batch).

- 2026-12-27 04:25 grammar-engineer: code, specs, tests and docs written; nothing compiled or run on EC2 (box off). The expected checks and the `known:` lines were recomputed with a node port of the generator of diagrams.rs, which gave the pinned numbers of MF_STRICT on main. Not committed: patch C:/Users/lhttjdr/.cobaltite/patches/T0487.patch (base 138c32b26). Needs EC2.

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-27 04:05 pm: dispatched, code first (box off).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

All gaps of the list were still open on 138c32b26. By item (evidence in the comments of Cobol.kg and the `known:` lines):

- Reported now:
  - before 19: POSITION NUMBER or IS with AT; one value of SET CONTENT that is no literal; the NOT phrase first in READ (was: before 18). READ at level 18 follows the readable page HRLHLHPDFB03 (lrpdfb06) of 2.2 Update 2 to 2.3 Update 2, not the pictures which only the sites hold (PM decision T0103).
  - before 2.3: AT with POSITION; a nonnumeric literal after AT, COLUMN, COL; ACCEPT ... ON EXCEPTION NEXT SENTENCE.
  - before 2.3 Update 1: NOT before >=, <=, EQUALS, EXCEEDS and their long forms, right after the subject only; START is not touched.
  - before 2.3 Update 2: METHOD-ID with FINAL and STATIC or EXTENSION together, also with other phrases between them; FOR TYPE; EQUALS in COMPUTE (HRLHLHNOTN of 2.3 Update 2 draws GUID-DAF10DD2).
  - before 24: IMPLEMENTS of OBJECT without its period. This changes levels 19 to 22 too (part of T0490).
- Accepted, with a source: PERFORM USING at 16, 17 (COBCH1660, GUID-2AE60433 of 2.2; for 2.1 itself nothing shows it, but 2.1 shares level 16); EQUAL in the boolean COMPUTE (GUID-AC747432 of 2.1); COLUMN without AT (AT not underlined in HRLHLHPDF805IMG, 822 of 2.1); the phrases of METHOD-ID in any order (GUID-C9A2889E of 2.1: "method-id Min using T static"); NEW PUBLIC (GUID-09EFFEEC of 2.1).
- MF_STRICT gaps: 19 76→74, 20 73→71, 21 45→43, 22 35→33 (IMPLEMENTS alone); note 4 in en/zh/ja. What is left at 16 to 18 is what the MF:19 lines say (T0489, T0490).

EC2, in this order (`C:/Users/lhttjdr/.cobaltite/ec2/ec2.sh t0487-mf-gaps '<cmd>'`):

1. `cargo check --locked --workspace --tests`
2. `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`, then copy docs/{,zh/,ja/}dialects/syntax-diagrams{.md,/} back
3. `cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -- --nocapture`
4. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages`
5. `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp`
6. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden -- --nocapture`; NIST in the batch

### Review

2026-12-27 04:31 reviewer (by reading; nothing built or run): RETURNED.

1. Confirmed, valid code reported at 2.3 to 2.3 Update 2: positionAfterAt is MF<19 (Cobol.kg:5708-5713), on the ground that the RM/COBOL chapter draws POSITION without AT. GUID-279929B9 and HRLHLHDRMF07IMG of 2.3 (named by HRLHLHDRMF01U915/U916 of ED23, ED23U1, ED23U2) draw AT { [ LINE {..} { COLUMN | COL | POSITION } {..} ] }; the specs GUID-279929B9.ebnf:201 and HRLHLHDRMF07IMG.ebnf:134 say so too. Bound: MF<2.3, as for AT "LIT9" from the same pictures. The generator does not join AT and POSITION, so no spec catches it. To correct with it: dialects.rs:2493-2499 (pins 19), strict-mode.md in en/zh/ja, and the POSITION known: lines (POSITION NUMBER after AT is of 3.0; if still taken at 18, its known: line says why).
2. Confirmed against the dating rule (a readable page of the version names the picture): EQUALS in COMPUTE is MF>=19 (Cobol.kg:5409-5411), but HRLHLHNOTN of ED23U2 and VC23U2 draws GUID-DAF10DD2 (EQUAL | EQUALS) as its example of the notation. Bound: 2.3U2. If the PM decides that a notation example does not date syntax, the comment, the spec @2.1-2.3 and the docs must name the page and say so. Tests dialects.rs:2500-2502 and docs in three languages follow.
3. Minor: finalWithStatic (Cobol.kg:684-689) sees adjacent words only. METHOD-ID M1 STATIC PUBLIC FINAL at MF:16 is not reported, while strict-mode.md says FINAL together with STATIC or EXTENSION is. Report it or narrow the claim, with a test.

Found right: READ with the NOT phrase first before 19 (lrpdfb06/b09 of HRLHLHPDFB03 have the same bytes from 2.1 to 2.3U2, fixed order; no rule on order and no example of the reversed form in the 2.x pages here); NEXT SENTENCE and the nonnumeric literal from 2.3; NOT >= from 2.3U1 and the exception after OR (HRLHLHPDF60Q); FOR TYPE from 2.3U2; PERFORM USING (COBCH1660 in ED22, ED22U1); COLUMN without AT; IMPLEMENTS from 24. Static extension together is in pages of 2.x and rightly not reported.
Not checked: that the counts of MF_STRICT are what the test prints (EC2), and warnings.

2026-12-27 08:02 reviewer, second look at a82af35a5 (by reading; only the three points): PASS.

1. AT with POSITION is MF<2.3 (Cobol.kg:5726), with NUMBER or IS MF<19 (5732), as the pictures of 2.3 and 3.0 draw them; tested at 2.2U2, 2.3 and 19.
2. EQUALS in COMPUTE is MF>=2.3U2; HRLHLHNOTN with GUID-DAF10DD2 is named in the grammar, both specs, the test and the docs; tested at 2.3U1 and 2.3U2.
3. finalWithStatic takes the other phrases of the header between the words (methodPhraseBetween); tested in both orders, at 2.3U1 and 2.3U2. Static extension stays unreported.
Docs equal in en/zh/ja, no task id in an added line. The test results are those the engineer logged; NIST is left to the batch.

## Notes for others
