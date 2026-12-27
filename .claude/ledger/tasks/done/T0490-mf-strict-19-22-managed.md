---
id: T0490
title: "MF strict gaps at 19-22, managed syntax (T0464-h)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 54
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: T0489
claims: Cobol.kg, diagrams.rs, mf specs
---

## Brief

Subtask T04900 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

Also (2026-12-27): marks by product version for 11.0 against 12.0 (level 24) and 6.0 against 7.0 (level 21), from the review of T0489; COMPUTE EQUALS at 18 and 19.

## Time

- 2026-12-27 10:28 → 10:35 grammar-engineer
- 2026-12-27 10:38 → 11:08 grammar-engineer
- 2026-12-27 11:19 → 11:36 grammar-engineer (return of the review)

## Log

- 2026-12-27 11:08 grammar-engineer: done, 6aac6f36c (parser defect) and 55e0d872c (marks, product marks, MF:11.0). Tests on the final tree: kg, grammars, parser, semantics, interp, graph all green, rules manual_pages and docs_contents 3/3 each, workspace check 0 warnings, golden full 3/3; on 6aac6f36c grammars, parser, semantics green. Not run: NIST, java, the rest of cli (batch).
- 2026-12-27 10:37 grammar-engineer: measured and decided, nothing edited in the worktree yet. Decision for each of the 183 level-checks (plain gaps at 16 to 22):
  - Sourced, no mark: 78 in ENUM (example "78 Monday." GUID-2A646F5E of 2.1; type GUID-DFCD0020); PERFORM VARYING name AS type FROM (GUID-A20DC585, GUID-9F37A708 of 2.1 on); USING identifier-10 (same words as USING local-name of GUID-4FAFD785 of 4.0, before that COBCH1660, GUID-2AE60433); ITERATOR-ID USING from 18 (Cumulative Changes 12.0 p. 75, GUID-EE7AAA74); AS IF from 19 (p. 68); EVERY ... CONTENT from 20 (general rules of HRLHLHPDFC0G); ITERATOR-ID SELF from 19 (GUID-A1AEE158 of 4.0); NULLABLE from 21 (GUID-40C97453 of 6.0); parameter with ATTRIBUTE (GUID-88EDFF44 of 2.1 on, in the procedure division header) and with a default value (Cumulative Changes 12.0 p. 92, 2.2; in the header GUID-6B8BB4BF of 3.0), as parameters stand in the method header from 17 (pp. 87, 88).
  - Marks: ITERATOR-ID SELF before 19; ITERATOR-ID EXTENSION before 24; NULLABLE before 21; TYPE TO before 24; ABSTRACT after PROPERTY and EVENT before 24; FINAL, OVERRIDE, REDEFINE, FOR there before 2.3 Update 2 (GUID-AD6B1202 of 2.3 U2 has them, 2.3 U1 not); an expression in SIZE of TABLE OF before 22; UNTIL EXIT of VARYING, VARYING AUTO, THROUGH literal, USING AUTO, USING with two declarations before 22 (GUID-0A827FF0 of 9.0); COMPUTE EQUALS before a numeric literal or an arithmetic operator before 20 (the boolean one stays from 2.3 U2, GUID-DAF10DD2).
  - Defect to fix with it: NULLABLE, ABSTRACT, REDEFINE, OVERRIDE and FOR after a field are read as a usage type by the catch-all of usageOperand (extra usageClause), and PROPERTY AS "P1" OVERRIDE ends in skipped text. propertyClause and a clause for EVENT get [AS literal] and these words, the type operand gets NULLABLE. Check what semantics does with the AS name.
  - Added by the PM: marks by product for 11.0 against 12.0 (ULENGTH, TYPE TO, CONSTANT in ENTRY and the rest of the @12.0 specs) and 6.0 against 7.0 (INSPECT ... OR), and a measurement of MF:11.0 by itself.

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-27 11:36 grammar-engineer: return fixed in 3ba52b6b3 (on 55e0d872c). 1 AUTO of VARYING MF>=7.0, 2 AS FIXED LENGTH MF>=7.0, 3 [IS] FINAL before memberPhrase (test iso_property_final), 4 SELF MF<4.0. 5: COBCH0753 is also in the message list of Server Express 4.0 SP2 (classic/emsynt.htm); its page for 7.0 says only "The INSPECT statement contains an OR operand after a BEFORE or AFTER phrase", the pages of 5.0 and 6.0 answer 404: OR not reported at 5.0 and 6.0, still reported before 5.0. The tests of the page examples add the header of the procedure division (GUID-F371F594 leaves it out after PROGRAM-ID, which HRLHLHPDF601 does not allow) and write END-PERFORM (GUID-6F526207 misprints "end perform"). Tests: grammars, kg, parser, semantics, manual_pages, docs_contents 52/52 binaries, interp green, workspace check 0 warnings, overview regenerated. Not run: golden full, NIST, java.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Gaps of strict mode at 2.2 to 12.0: 183 to 0. Measured: MF:16 577/845, MF:17 561/846, MF:18 387/622, MF:19 336/530, MF:20 266/378, MF:21 186/339, MF:22 119/283, MF:11.0 54/195, MF 20/95; every rest is a sourced exception with its page in the `known:` line.
- Of the 183, part became marks, part sourced exceptions: the list is the first log entry.
- ✔ in the version table for the product each measured dialect stands for (2.2, 2.2U1, 2.3U2, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0). 2.1, 2.2U2, 2.3, 2.3U1, 3.0, 6.0, 8.0, 10.0 stay ◐: not measured by themselves.
- Limit: COMPUTE EQUALS before an item or a function alone is not reported at 18 and 19, as it can be boolean.
- Tests: micro_focus_phrases_of_a_field_are_no_types, micro_focus_syntax_by_product; changed with reason: micro_focus_2_3_updates_by_product, micro_focus_syntax_of_levels_20_and_21, micro_focus_level_12_reports_what_its_pictures_do_not_draw.

### Review

2026-12-27, commits 6aac6f36c and 55e0d872c, by reading, no tests run: **RETURNED** for three false reports of strict mode.

1. Confirmed: `PERFORM VARYING AUTO` is reported at 7.0 and 8.0, whose own pages use it: "perform varying auto e through type E1::values" in GUID-F371F594 of 7.0, 8.0, 9.0, 10.0 and 11.0 (ED and VC, ja; 6.0 has none), and "perform varying auto item thru items" in GUID-6F526207 of VC 8.0. So AUTO of VARYING is of 7.0 on, 10.0 too (its report at level 23 is older than this commit, and as wrong). Cobol.kg `varyingThrough` (`MF<9.0`, `MF<23 MF>=24`), the `known:` line of GUID-0A827FF0.ebnf, `micro_focus_syntax_by_product` (9.0, 11.0, 12.0), `micro_focus_level_12_...`, and the docs. No page before 9.0 was found for the literal after THROUGH, UNTIL EXIT of VARYING or USING AUTO; at 2.1 to 6.0 the report of AUTO is right.
2. Confirmed: `AS FIXED LENGTH` of CALL "in 12.0 alone" is wrong. HRLHLHPDF804, the page which the test names, has a syntax rule and a general rule for it in 7.0, 8.0, 9.0, 10.0 and 11.0 (not 5.0, 6.0), as has the English 11.0 (zT1DeO05piHeLOQeb9MuKA). Only the picture lacks it (11.0 draws it nowhere; the note in GUID-53ED6D97@12.0.ebnf says "after the statement"). The mark (Cobol.kg `fixedLength`, `MF>=12.0`) must be `MF>=7.0`, with sourced lines, test and strict-mode.md. 11.0 was right before this commit.
3. Confirmed by reading (6aac6f36c): `propertyClause` tries `memberPhrase` before `[IS] FINAL`, and `memberPhrase` is `%only(MF ...)`. So `PROPERTY FINAL` without IS is now objected to in strict mode for ISO and the others which had it. Koopa's tests have only `IS FINAL`. Put `[IS] FINAL` first, or take FINAL out of the marked rule, and add a test at ISO.
4. Minor: "From 3.0: ITERATOR-ID SELF": GUID-A1AEE158 of 3.0 has no such example, 4.0 is the first. The product mark can say `MF<4.0`.
5. Doubt: the contents of 5.0 and 6.0 list the message COBCH0753 "OR in INSPECT BEFORE/AFTER", so OR may be known there; look at it before 6.0 reports it.

Default mode: OVERRIDE, FOR, FINAL, REDEFINE and ABSTRACT are phrases only after PROPERTY or EVENT, NULLABLE only after a type and not before AS; no valid field found that is read differently.
Sourced exceptions looked at, all right: 78 without a value, VARYING AS FROM, PERFORM USING (COBCH1660), attributes and default values of parameters, NULLABLE, AS IF, SELF from 4.0, CONTENT in XML GENERATE. Marks which held: FINAL to REDEFINE from 2.3 Update 2, NULLABLE from 6.0.
The ✔ marks: each named product is the one its measured dialect stands for (MF:16 is 2.2, MF:18 is 2.3 Update 2 ...), pinned with 0 gaps. But the pin counts only what is not reported; the false reports of 1 and 2 pass it, so 7.0, 9.0 and 11.0 hold only after the fix.

### Second review

2026-12-27, commit 3ba52b6b3, by reading, no tests run: **PASS**. Findings 1 to 4 are closed, each with a test.

1. AUTO after VARYING from 7.0, 10.0 too, with the examples of GUID-F371F594 and GUID-6F526207 as tests; USING AUTO, the literal after THROUGH and UNTIL EXIT keep their marks.
2. AS FIXED LENGTH from 7.0, after BY REFERENCE and BY CONTENT, with sourced lines and a dynamic-length item as a test.
3. `[IS] FINAL` is tried first; `iso_property_final` covers ISO 2002, 2014 and the latest with and without IS, and OVERRIDE stays reported. For Micro Focus FINAL keeps its mark from 2.3 Update 2, also with IS, and ABSTRACT that of 12.0.
4. SELF from 4.0, by the product.
5. INSPECT ... OR is no longer reported at 5.0 and 6.0. It rests only on the title of COBCH0753 in their contents (the page HRERRHSERRJG itself is not in reference/), and the text says "no page says that it is an error". Acceptable, as it only drops a report; the title alone does not show that OR was valid there. No list of messages of 2.3 Update 2 to 4.0 is here either, so whether 4.0 has the message is not known.
Minor, no return: the note of GUID-53ED6D97@12.0.ebnf still says that 11.0 draws AS FIXED LENGTH "after the statement"; the picture of the Japanese 11.0 does not draw it.

## Notes for others

- Possible follow-up: measure each product of a shared level by itself (2.1, 2.2U2, 2.3, 2.3U1, 3.0, 6.0, 8.0, 10.0), as MF:11.0 now is.
- The semantics refuses PROPERTY with NOPRESERVECASE also when AS gives the external name; not changed.
