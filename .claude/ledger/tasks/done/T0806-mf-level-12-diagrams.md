---
id: T0806
title: Micro Focus - syntax diagrams of Net Express 5.1 WP1 and Server Express 4.0 SP2 / 5.1 WP2 which differ from the specs (CALL, USAGE, PERFORM, SET, CLASS-ID, SELECT XML, DISPLAY WINDOW)
state: merged
priority: high
owner: grammar-engineer
size: M
estimate_h: 1.0
progress: 100
actual_min: 28
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: [T0488, T0791, T0802]
claims: [tests/diagrams specs of level 12, marks of these clauses in the MF grammars]
commits: [cf12cc3a6]
---

## Brief

The pictures found by T0802 show older syntax than our specs. The candidates, with pages and specs, are in the Result of `T0802-missing-syntax-pictures.md`. They were read by eye beside another picture, not against the specs: confirm each from the picture first.

Done: variants of level 12 in the `diagrams` test naming the page; strict mode reports what level 12 does not have; compatibility table and overview, en/zh/ja.

`lhpdf830` DISPLAY SUBWINDOW/WINDOW has no spec at all: draw it, or say why it is left out.

## Time

- 2026-12-27 08:26 → 2026-12-27 08:39 grammar-engineer (with the addition to T0488)
- 2026-12-27 08:42 → 2026-12-27 08:45 grammar-engineer (return, together with T0811; 3 min counted here)

## Log

- 2026-12-27 10:22 grammar-engineer: tested and committed as cf12cc3a6 (branch t0487-mf-gaps).
- 2026-12-27 pm: created from the report of T0802.

- 2026-12-27 08:39 grammar-engineer: code, specs, tests and docs written; blocked: needs EC2 (nothing compiled or run).
- 2026-12-27 08:45 grammar-engineer: the four points of the review done, patch refreshed; blocked: needs EC2 (nothing compiled or run).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Tests on EC2, 2026-12-27: each commit green with kg, grammars, parser, semantics, interp, graph and cli analyze_sources + graph; at the last of the four also check --workspace --tests without warnings, cli coverage, project, settings, rules manual_pages + docs_contents, golden full (cobol85 510/510, cobol85_pp 459/459). NIST not run (batch). The box showed that MF<NE5.0 does not cover Server Express: its products have terms of their own (MF<SX5.0).

Uncommitted in the worktree. Patch C:/Users/lhttjdr/.cobaltite/patches/T0806.patch, on a82af35a5 + T0800 + T0488; applies also after T0791 and T0802.

- Every candidate was confirmed from the picture against the spec text. Nine pictures are a book of their own in the `diagrams` test (tests/diagrams/mf12, lists/mf12, `diagrams_of_micro_focus_level_12`): versions 4.0SP2, 5.0, 5.1. They are not versions of the main book, as that needs all families settled (T0441). FLAG is not checked there.
- Marks (Cobol.kg), reported before level 13: STATIC, access modifiers, IMPLEMENTS and ATTRIBUTE in CLASS-ID; AS, AUTO and a literal in PERFORM VARYING; PERFORM USING. CHECK VALIDITY before NE 5.0, [NOT] LINE ADVANCING before NE 5.1. New: CUSTOM-ATTRIBUTE after the period of CLASS-ID (lhpdfx03), at NE 5.1 alone; it was skipped text.
- Not marked, against the candidate list: arithmetic expressions in CALL (format 2 of the same page, lhpdf829, has them), several receiving items of SET (formats 6 and 9: lhpdfc12, lhpdfc35), THRU.
- `micro_focus_managed_by_level` had CLASS-ID ... STATIC from level 12 by the word table alone; the picture has none, so it is from 13 now. 13 to 15 have no picture and are not reported.
- lhpdf830 is left out: one edition draws it, no rule, braces do not close (docs/dialects/compatibility-notes/diagrams.md, Pictures of level 12; test `display_subwindow_of_lhpdf830_is_not_taken`).
- After the review: AUTO and the literal of PERFORM VARYING, and PERFORM USING AUTO, are in micro_focus_level_12_reports_what_its_pictures_do_not_draw; each form there also runs at MF:13 and MF:15 (KEY and SET SIZE = stay reported there by their older marks, 16 and 18). lhpdfc52 and lhpdfc53 name the numbers of the drawing.

To run on EC2: `-p cobaltite-parser -p cobaltite-grammars`; the overview with COBALTITE_WRITE_OVERVIEW=1, then copy the pages back (new page mf12.md in three languages; without it syntax_diagram_overview_is_current fails); `-p cobaltite-rules --test manual_pages --test docs_contents`; check --workspace --tests; `-p cobaltite-semantics -p cobaltite-interp`; golden full.

### Review

2026-12-27 08:43 reviewer (by reading; nothing built or run): RETURNED, for tests and two sentences of the docs. No wrong mark found.

1. Two new marks have no test: PERFORM VARYING AUTO A THROUGH B, and PERFORM VARYING A THROUGH "abc", reported before 13. micro_focus_level_12_reports_what_its_pictures_do_not_draw has AS and KEY only, and mf12/lhpdfb18.ebnf does not make these sentences. The table in diagrams.md claims both. Add them to the test.
2. "Levels 13 to 15 ... not reported" (diagrams.md, three languages) names CLASS-ID, PERFORM USING and AS of PERFORM. AUTO and the literal are not reported there either (%only(MF<23 MF>=24) takes 13 to 22): add them. Only CLASS-ID STATIC is tested at 13, the rest at MF:19: run the sources of the test at MF:13 and MF:15 too (KEY and SET SIZE = have older marks, check them apart).
3. diagrams.md, three languages, and the Result: "several receiving items, which format 1 has" names the wrong format. Format 1 of lhpdfc03 is the switch setting (lhpdfc08, mnemonic-name TO ON/OFF); identifiers are received by format 6 (lhpdfc12) and format 9 (lhpdfc35). The decision not to mark stays right.
4. Minor: lhpdfc52 and lhpdfc53 draw identifier-15/16, condition-name-2/3, identifier-17/18 and arithmetic-expression-1; the specs number them otherwise and do not say so, as lhpdfx03.ebnf does.

Checked and right:
- The nine pictures of NE 5.1 WP1 (each the same bytes in SX 5.1 WP2) and lhxmls01 of SX 4.0 SP2 and SX 5.0-ja against the eleven specs. USAGE IS is drawn in brackets; the 3.0 spec explains the same reading.
- Text search of the level 12 books here (NE 4.0 to 5.1, SX 4.0 to 5.1): none shows a reported form. The STATIC of lhcpro 5.1 is on a data item and a METHOD-ID, IMPLEMENTS is about FACTORY and OBJECT, "class-id. B data is private" keeps its own unmarked alternative. CHECK VALIDITY is in the text of 5.0, not of SX 4.0 SP2; LINE ADVANCING of lhxmls01 is in 5.1 only. So STATIC from 13 is right for CLASS-ID; the word table alone gave 12.
- Default mode and other dialects: every other change is a strict mark, or a split of one alternative into two. Only CUSTOM-ATTRIBUTE after the period of CLASS-ID is new.
- Left unmarked, reasons hold for THRU (lhpdfb01: "THROUGH and THRU are equivalent") and lhpdf830 (picture read, the brace after DISPLAY does not close). lhpdf829 draws the arithmetic expressions of CALL, with a prototype name which can stand alone. Several receiving items of SET hold by formats 6 and 9, see 3.

## Notes for others
