---
id: T0485
title: "MF syntax refused at 3.0-8.0 and level 16, in Cobol.kg (T0464-c)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 78
progress: 100
state: merged
worktree: ../koopa-rs-t0485-mf-grammar-t04850
branch: t0485-mf-grammar-t04850
depends: T0463
started: 2026-12-25 14:46
updated: 2026-12-25 16:13
claims: crates/cobaltite-grammars/kg/Cobol.kg, diagrams.rs, mf specs
commits: c5a96f991, df7251a49, 358ace011
---

## Brief

Subtask T04850 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time
- 2026-12-25 14:46 → 15:51 grammar-engineer (65 min)
- 2026-12-25 15:58 → 16:09 grammar-engineer (11 min)
- 2026-12-25 16:11 → 16:13 grammar-engineer (2 min)
- 2026-12-25 15:53 → 16:03 reviewer (10 min, review)
- 2026-12-25 16:09 → 16:17 reviewer (8 min, re-review)
- 2026-12-25 16:12 → 16:15 reviewer (3 min, re-review 2)

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 14:49 grammar-engineer: started; read T0464 split (row c) and T0486 Result/notes.
- 2026-12-25 15:10 grammar-engineer: grammar and specs done. STRING without DELIMITED MF<20 -> MF<18 (GUID-F9CE37EA: 2.3 is level 18); REWRITE of a collection FROM a literal (%at KEY) from 18, record REWRITE keeps MF<20; both data-division headers left out at 20-21 only after a present identification division (headlessDataDivision; first try inside dataDivision made phantom programs after errors, lifting `body` to a top-level helper broke 20 ACU DISPLAY SCREEN sentences, bisected: own where-body now); EXIT ITERATOR template without YIELDING; OPERATOR-ID MF<2.3U1 dropped; 7 specs re-dated to 2.1 by ED21, 8 @2.x specs deleted, HRLHLHPDFC49IMG@2.2-2.2U2 -> @2.1-2.2U2; 8.0 missing image fetched (a flowchart: not-syntax). diagrams: coverage gaps 0 at 3.0-12.0, 6.0/7.0/8.0 complete; strict MF:19 530/181/76 (17 native STRING sentences sourced at 18,19). dialects 162/162. progress 55 (grammar, specs, tests done; docs, overview, golden left).
- 2026-12-25 15:23 grammar-engineer: docs en/zh/ja (compat notes 4 and 7, strict-mode, diagrams, evidence micro-focus, todo items removed, reference README row + SHA256SUMS), overview regenerated (6 pages). diagrams 10/10, dialects 162/162, manual_pages 3/3, check 0 warnings. Golden full first run: 461 diffs, cause: the label identificationDivision in the restructured programDefinition took env and data divisions as children (labels bind to the rest of the sequence); wrapped in parentheses, rerunning. progress 80.
- 2026-12-25 15:42 grammar-engineer: paren fix left 1 golden diff, SM103A.CBL (cobol85 without preprocessing, 484:20 -> 48:62). Restored the original programDefinition with a guard `%not (levelNumber | 78)`; still differed. Bisected on EC2 (variants without guard / without headless): headless caused it. Cause: keywords in scope; what headless could begin with (recordDescriptionEntry -> copyStatement) made COPY a keyword in the program, so `SOURCE-COMPUTER. COPY K3SCA.` lost COPY as computerName (main parses it as a computer name; dataDivision's own copyStatement is not counted, since Scoped rules are seen by their unqualified name "body", which environmentDivision's body already took). Fix: headless writes out its first entry as constantEntry | dataDescriptionEntry (COPY and placeholders cannot start there anyway). SM103A back to 484:20. Rerunning all. progress 90.
- 2026-12-25 15:51 grammar-engineer: the guard changed the message of K3SML.CPY (its lookahead took "8" as the furthest match: programDefinition instead of dataDescriptionEntry_format1). Dropped the guard; programDefinition now takes headlessDataDivision only after the identification division or, without it, after the environment division. Test extended (env only; entries alone do not begin a program). All green: diagrams 10/10, dialects 162/162, golden full 0 diffs, semantics+interp 63 binaries ok, NIST samples 5/5, check 0 warnings. Committed c5a96f991. progress 100.

- 2026-12-25 16:02 reviewer: review of c5a96f991: RETURN, 4 must-fix. (1) Cobol.kg stringStatement `%except(MF<18 …)` and rewriteStatement `%only(MF>=18) literal (%at KEY)` accept at product 2.2U2 (level 18), whose pages lack both: GUID-F9CE37EA@2.2U1-2.2U2 draws DELIMITED in every group, GUID-7FC564F6@2.1-2.2U2 FROM identifier only, lrpdfc21 too; product marks exist (MF<2.3U1, MF<2.3U2 precedent) -> MF<2.3 / MF>=2.3; dialects.rs micro_focus_statements_by_level_and_drawing (before_18 over all_versions) now pins acceptance of `STRING A INTO B.` at 2.2U2, and the REWRITE test has no 2.2U2 case; fix tests, comments and notes ("levels 18 and 19", "from level 18", BEC9A678 known lines). (2) The 2.3 dating of both rests on ED23 bytes of 3.0, while this commit's strict-mode.md:50 (en/zh/ja) says ED22U1/ED22U2/ED23 pictures "date nothing (T0102)": either state why a picture named by a readable ED23 page dates 2.3 (T0103 rule) and narrow that sentence, or the refusal stays at MF<19. (3) rewriteStatement: the new first alternative lacks FLAGOSVS FLAGDOSVS FLAGVSC2 ICONMF, so FLAG"OSVS"/"DOSVS"/"VSC2" no longer flag `REWRITE C FROM "x" KEY …` at any level >=18 (before: flagged by `%except(MF<20 FLAGOSVS …)`); carry the terms of the record alternative and add a FLAG test. (4) todo.md item on ENUM-ID PARTIAL/FINAL/ABSTRACT/CUSTOM-ATTRIBUTE at 16-17 ("keep or remove, T0485") deleted, conclusion only in a Cobol.kg comment: add it to the strict-mode note (en/zh/ja). Checked OK: programDefinition restructure equivalent (omitted* always match); headless only after id/env division, tested at 19/20/21/22/MF and alone; OPERATOR-ID mark drop + test; EXIT ITERATOR template; 8 @2.x specs removed (overview 860->852 consistent); MF_COVERAGE/MF_STRICT vs compat tables; en/zh/ja parity, CJK spacing; reference README + SHA256SUMS (image gitignored, present in main checkout). Doubt: headlessDataDivision copies dataDivision's body list without a keep-in-step note.
- 2026-12-25 16:09 grammar-engineer: review fixes committed df7251a49 (all 4 must-fix + optional comment; details in Result). Dialects 163/163, diagrams 10/10, golden full 0 diffs, semantics+interp ok, check 0 warnings. progress 100.

- 2026-12-25 16:16 reviewer: re-review of df7251a49 (c5a96f991..df7251a49): items 1-3 resolved (MF<2.3 marks, before_2_3 + 2.2U1/2.2U2/2.3U1 cases; ED23 pages GUID-0BD5F787/GUID-54161CCB stored, name F9CE37EA/7FC564F6, SHA256SUMS lines, T0102 sentence narrowed en/zh/ja; FLAG terms back, FLAG test OSVS/DOSVS/VSC2 at 2.3/20/MF; keep-in-step note added). Item 4 docs OK, but 1 must-fix in its new test: dialects.rs:1738-1741 micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17 writes `.\` + newline (Rust line continuation), so the source is `ENUM-ID E1 IS PARTIAL.78 RED VALUE 1.END ENUM.` (no separators; `PARTIAL.78`, `1.END`); and the 18+ check is only `assert_ne!(…, [])`, so it can pass on an objection to anything. Use `\n` and assert the objected word is the modifier (e.g. compare with `ENUM-ID E1.` at 18, which has none).

- 2026-12-25 16:13 grammar-engineer: re-review fix 358ace011: ENUM-ID test source had `.\` line continuations (lines glued); now `\n`; from 18 it asserts the objection is the first word of the modifier only, and ENUM-ID E1 alone has none at 18, 19, MF. dialects 163/163, check 0 warnings.

- 2026-12-25 16:15 reviewer: re-review of 358ace011 (df7251a49..358ace011, test only): PASS. Source uses \n; from 18 the only objection is the modifier's first word (matches the mark starting at [IS] / CUSTOM-ATTRIBUTE in enumIdParagraph); plain ENUM-ID E1. has none at 18/19/MF. No must-fix left for T0485.

## Result

- 2026-12-25 16:09 review fixes, commit df7251a49: (1) STRING without DELIMITED and REWRITE of a collection FROM a literal by the product mark MF<2.3 (2.2U2 objects to both; tests: before_2_3 in micro_focus_statements_by_level_and_drawing, 2.2U1/2.2U2/2.3U1 cases in micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6); BEC9A678 known lines and en/zh/ja wording. (2) Pages exist: ED23 GUID-0BD5F787 (STRING) and GUID-54161CCB (REWRITE Collection) are readable and stored (reference README row 107, SHA256SUMS lines); cited in grammar, tests and strict-mode note, whose T0102 sentence now says picture bytes alone date nothing. (3) REWRITE literal alternative has FLAGOSVS FLAGDOSVS FLAGVSC2 ICONMF again; FLAG test for OSVS, DOSVS, VSC2 at 2.3, 20, MF. (4) ENUM-ID PARTIAL/FINAL/ABSTRACT/CUSTOM-ATTRIBUTE at 16-17 in the strict-mode note en/zh/ja, with a new test micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17 (none existed). Optional keep-in-step comment added. Tests: diagrams 10/10, dialects 163/163, manual_pages 3/3, golden full 3/3 (0 diffs), semantics+interp 63 binaries ok, check 0 warnings; overview regenerated, unchanged.
Commit c5a96f991 in t0485-mf-grammar-t04850 (from main dc4fe1c8c).

Refusals removed (each with its test in crates/cobaltite-parser/tests/dialects.rs):
- STRING without DELIMITED at levels 18 and 19 (MF<20 -> MF<18; GUID-F9CE37EA): micro_focus_statements_by_level_and_drawing (before_18); GUID-BEC9A678 native sentences sourced at 18/19 (diagrams).
- REWRITE of a collection FROM a literal (… KEY) at 18 and 19 (GUID-7FC564F6); record REWRITE FROM a literal keeps MF<20: micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6 (still objected at 16, 17).
- Working-storage entries without DATA DIVISION and WORKING-STORAGE SECTION headers at 20 and 21 (GUID-CDE1F36E), after the identification or environment division: micro_focus_entries_without_data_division_and_section_headers_guid_cde1f36e (objected at 19, 22, MF; entries with no header before them do not begin a program).
- OPERATOR-ID B-NOT/B-LEFT/B-RIGHT at 16 to 2.3 (MF<2.3U1 dropped; ED21 OPERATORIDEXT2010IMG): micro_focus_operators_from_2_1_operatoridext2010img; micro_focus_2_3_updates_by_product now checks the 2.3U1 message with DBCS.
- EXIT ITERATOR at 16 was a template defect (YIELDING), not a grammar refusal: micro_focus_exit_iterator_from_2_1_guid_08d4e27f; MF:16 known line removed.
Refusals added: none.

ED21 re-dating: 7 specs name 2.1, 8 @2.x specs removed, HRLHLHPDFC49IMG@2.1-2.2U2. 8.0 missing image GUID-1BC55C38 fetched: flowchart, not-syntax (reference row + SHA256SUMS; file in main checkout reference/). Coverage gaps 0 at 3.0-12.0; MF_STRICT MF:19 530/181/76.

Tests (EC2): diagrams 10/10, dialects 162/162, golden full 3/3 (0 diffs), semantics+interp 63 binaries all ok, NIST samples 5/5, manual_pages 3/3, cargo check --workspace --tests 0 warnings. Overview regenerated (6 pages en/zh/ja).
Docs en/zh/ja: compatibility README (tables, gaps, notes), strict-mode, diagrams notes, evidence/micro-focus, todo.md (items removed), reference/README.

Golden: no expectation changed. Two intermediate golden diffs found and fixed at their cause (log 15:42, 15:51): SM103A (keywords in scope) and K3SML message (a `%not (levelNumber | 78)` guard's lookahead counted as the furthest match; replaced by restructuring programDefinition).

## Notes for others
- 2026-12-25 16:09 grammar-engineer: for PM: the page GUID-54161CCB of every version from ED21 on (2.1 to 2.3U2) has the example `rewrite stringList from "ITEM REWRITE" key 0`, a literal after FROM, though the 2.1-2.2U2 picture draws an identifier only. If text examples count, REWRITE of a collection FROM a literal could be accepted from 16; kept at the product 2.3 as asked.
- 2026-12-25 15:51 grammar-engineer (for cobaltite-core owners, not claimed here): keywords in scope (grammar.rs add_all_keywords_in_scope/add_all_leading_keywords) mark Scoped rules as seen by their unqualified name, so every `where private def body` after the first one met is skipped; e.g. dataDivision's copyStatement does not make COPY a keyword, while the same rule elsewhere does (SM103A `SOURCE-COMPUTER. COPY K3SCA.` parses COPY as a computer name only because of it). Also a `%not` lookahead's inner match counts as the furthest match in messages. Worth a task; changing it moves golden messages.
- 2026-12-25 12:17 pm: added from T0486 (Result/Notes): PM accepted the amc ED21 bundle as 2.1 evidence (only ED21; ED22U1/ED22U2/ED23 stay excluded per T0102). Re-date OPERATORIDEXT2010IMG, ITERATORID2010IMG, GUID-451A097C, GUID-BA83AAC3, HRLHLHDEBU04IMG, HRLHLHOOXT01IMG, HRLHLHPDFC48IMG to 2.1 (drop their @2.1 specs), HRLHLHPDFC49IMG@2.2-2.2U2 takes 2.1; drop MF<2.3U1 on B-NOT/B-LEFT/B-RIGHT in Cobol.kg; update micro_focus_2_3_updates_by_product (tests/dialects.rs). Record the decision and its basis in docs/evidence (en/zh/ja). Estimate +1.5 h.
- 2026-12-25 12:19 pm: from T0486 review: when re-dating by ED21 also update the "pending / amc copies do not date" wording in docs/evidence (en/zh/ja), reference/README row and todo.md; ENUMID2010IMG spec claims icons NET JVM from 2.1 while the old ja 2.1/2.2 icon line showed only NET; add a note.
- 2026-12-25 12:37 pm: from T0482: HRLHLHPDF901IMG at MF:16-18 is a known gap (ja 2.x pages draw lrpdf901 without the mnemonic-name); if the ED21 English HRLHLHPDF901IMG-low.gif can be fetched from amc ED21 (now accepted), re-date it and remove that known line.
- 2026-12-25 12:40 pm: correction: the HRLHLHPDF901IMG 16-18 line is being made "flagged (sourced)" in T0482 (en 2.1 HRLHLHPDF902 text); no action for T0485.
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:52 pm: verified c5a96f991; review dispatched. Core follow-up -> T0530.
- 2026-12-25 15:58 pm: review returned 4 must-fix (2.2U2 at level 18; ED23 dating; FLAG terms; todo conclusion). Ruling on item 2: ED23 picture dates 2.3 only with a stored ED23 page naming it (T0102 C2-C6); bytes alone date nothing. Sent back.
- 2026-12-25 16:09 pm: fix df7251a49 verified; re-review sent. Example-vs-picture conflict (GUID-54161CCB 2.1-2.2U2) -> T0531.
- 2026-12-25 16:11 pm: re-review: items 1-3 pass; 1 must-fix in the new ENUM-ID test (line continuations, weak assert). Sent back.
- 2026-12-25 16:12 pm: 358ace011 verified; re-review sent. GUID-54161CCB question is T0531.
- 2026-12-25 16:13 pm: re-review PASS (358ace011); ready-to-merge (batch 265).
- 2026-12-25 16:53 pm: merged in batch 265 (main 6c6a8c9d7).
