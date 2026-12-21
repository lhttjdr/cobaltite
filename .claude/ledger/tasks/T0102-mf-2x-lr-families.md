---
id: T0102
title: "MF 2.1–2.3: 55 Language Reference families without 2.x versions; re-check 80 before: lines; read lrpdf605/307/607, lrfrnt01"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 7
actual_min: 22
progress: 25
started: 2026-12-22 03:28
finished:
worktree: ../koopa-rs-t0102-mf-2x-lr-families
branch: t0102-mf-2x-lr-families
depends: [T0036, T0165, T0167]
claims: [crates/cobaltite-parser/tests/diagrams/mf specs of LR families, diagrams.rs lists, docs/{,zh/,ja/}compatibility-notes.md micro-focus-2x, evidence.md T0037 section, syntax-diagrams overview]
  - crates/cobaltite-parser/tests/diagrams/mf/** (LR families)
  - docs/{,zh/,ja/}compatibility-notes.md: micro-focus-2x section
  - docs/todo.md: MF strict section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-22 04:43
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 55 Language Reference families with no 2.x versions and no before:, the re-check of 80 before: lines at 2.1–2.3, and the pages lrpdf605, lrpdf307, lrpdf607, lrfrnt01. Also bring the micro-focus-2x section of compatibility-notes.md (en/zh/ja) up to date (T0037 note). Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → 03:50 grammar-engineer (22 min)
- 2026-12-22 04:43 → (open) grammar-engineer (research)

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)
- 2026-12-22 03:28 grammar-engineer: started; worktree created from main
- 2026-12-22 03:45 grammar-engineer: inventory (node script over mf/*.ebnf): 55 families lacking 2.1 without before: (10 non-GUID: BKUI 3, DRMF 4, PDF605, PDFC48, ITERATOR-ID; 45 GUID LR families: RM/COBOL chapter, JVM COBOL sections of the LR, U* functions 2.2U2, collections, type specifiers ...); 80 before: lines confirmed. Re-check finds lines whose value differs at 16-18 (XML GENERATE SUPPRESS from 2.2U2, CONSTANT from 2.2U1 with grammar mark MF>=17, ACCEPT format 6 first in 4.0, SET SIZE OF format 18 from 4.0). before: is not checked at partial levels today (diagrams.rs skips them): plan = check it there, and add 'accepted from <version>'. Size: estimate 1.4 h is far too small; remaining about 6-8 h (55 page comparisons by amc SHA-256, 80 lines, diagrams.rs change, EC2 rounds, docs en/zh/ja). progress 10% (inventory step of 5)

- 2026-12-22 03:50 grammar-engineer: amc comparison (curl, SHA-256 of the image of each 2.x page vs VC30/Eclipse) of the 55 families done; results in Result. Uncommitted in the worktree: diagrams.rs before: checked at partial levels, 'before: accepted from <version>', PARTIAL_OPEN skip of flagged partial-level before checks (not built or tested; the by_level 'first = versions[0]' edit not applied). Round wrapped up by PM; no EC2 used, no commit. progress 25% (inventory + 55 comparisons of 5 steps; no spec written)

## Result

Handed back (round wrapped up 03:50), no commit. Worktree ../koopa-rs-t0102-mf-2x-lr-families has an uncommitted, untested diagrams.rs change (see log 03:50); review or discard it.

Findings (amc ED21/ED22/ED22U1/ED22U2/ED23 html pages vs VC30/Eclipse, SHA-256 of images, 2026-12-22):
- Same bytes as 3.0 in all of 2.1-2.3 -> name 2.1-2.3: GUID-0740A5E1, 195508FF, 2D5E9319, 331BF2A9, 3D15DAE2, 4E4ADEB5, AF08148C, C37C8AC1, CC6330AE; HRLHLHDRMF01/02/08IMG.
- BKUIUIWNSY01-03: same bytes 2.2U1-2.3; 2.2 has the page, image 404; 2.1 no page.
- U* functions (089C6A29, 479B0384, 820A7196, C4662DEF, D2247C4E, D7B34C6C): already 2.2U2-2.3; no page in 2.1-2.2U1 -> before: (date from Cumulative Changes still to find).
- Only 2.3 has the 3.0 bytes, no page before: 4D853FB7, 52989D8B, 75666983, B06EF9E6, D782A2EF, DB8D444E, EE1CD0E2, F772A985 (DECLARE: came with 2.0 for managed, before line of 628E45F0 -> accepted).
- Other bytes in 2.1-2.2U2, 2.3 = 3.0 -> @2.1-2.2U2 specs to transcribe: 5D2A7FDC, 9E6464A9, CC1F738A, EB68BB01, FCE41781, HRLHLHDRMF07IMG (2.2U2 has its own png 5d3fae).
- RM chapter in 2.1-2.2U2 draws older images: DRMF04 = "NUMERIC SIGN IS TRAILING SEPARATE" (GUID-120E9C49 3.0: TRAILING alone); DRMF05 = USAGE COMP-1/COMP-6/COMP (BEFE7D3F subset; 19C46888 BINARY(n) absent); DRMF06 (2.1-2.2U1 gif, 2.2U2 png) for 279929B9; DRMF07 for 1CDEB574. 2.3 = 3.0.
- Relation condition: lhpdf605.gif of 2.1-2.2U1 and HRLHLHPDF605IMG-low.gif of 2.2U2/2.3 have the bytes of GUID-63DF25DD of 3.0 (all 2.x -> name 2.1-2.3); local lrpdf605.gif (HRLHLHDPF608) draws the same syntax. HRLHLHPDF605IMG and GUID-5654E958: 2.x lacks NOT before >= and NOT EQUALS/EXCEEDS -> @2.x specs + PARTIAL_OPEN.
- No page in any 2.x: 501EA7C4 ALLOCATE, AA225442 FREE, AB420206 JSON GENERATE, C858519F \$REGION -> before: with dates.
- Page without the image: 30277FCB (DBCS class, no image in 2.x), 451A097C (INSPECT: lrpdf917-920 only), BA83AAC3 (STOP: lrpdfc19/c20 only), CEC56D88 (2.3 page has F772A985 only), DAF10DD2 (lrpdf816 also in 3.0), E8D2C1D1 (2.x has GUID-8A2449BE instead), ITERATORID 2.1-2.2U1 (page, no image), HRLHLHPDFC48IMG (lrpdfc48.gif): to read.
- Re-check of the 80 before: lines: values differ at 16-18 for XML GENERATE SUPPRESS (117DEEB2, 846684AB: from 2.2U2), CONSTANT (E062B05B: from 2.2U1, grammar MF>=17), ACCEPT format 6 (8DFE6307, first 4.0), SET SIZE OF (set-size-of-dynamic via C49355E8); to check: PERFORM lrpdfb13-16, B76959B4 (40R), method_definition_format_2, move-format-3, C55, 607. The rest (flagged, came 5.0+) hold.
- Fetched images are in the session scratchpad only (not stored in reference/); next session refetches (curl; node fetch fails on amc's certificate chain).
Remaining estimate: about 6-8 h.

## Notes for others

- 2026-12-22 03:05 pm: note from T0101: compatibility-notes.md micro-focus-2x (en/zh/ja ~line 717) PARTIAL_OPEN count is now 27, not 21 (fbdabe4e5).
- 2026-12-22 PM: handed back at round wrap-up, 25%. Re-estimated 7 h (1.4 was far too small: 55 families, 80 before: lines). Blocked on T0036 (both edit crates/cobaltite-parser/tests/diagrams/**); resume after T0036 merges, starting from the uncommitted diagrams.rs change in the worktree (review it first). Store the fetched 2.x images in reference/ next round (curl; node fetch fails on amc cert chain). Known wrong before: values: XML GENERATE SUPPRESS (2.2U2), CONSTANT (2.2U1), ACCEPT format 6, SET SIZE OF.

- From T0036 re-review (tasks/T0036-mf-syntax-coverage-cells.md Log 04:38): the PASSWORD reason text (HRLHLHPDF206IMG@4.0-5.0.ebnf:8 and 28 more) says only OSVS/DOSVS/VSC2 reserve it, but words/MF-VSC2.txt lacks PASSWORD while MF-ENTCOBOL/MVS/OS390 have it; fix the reason text when touching those specs.
- 2026-12-22 PM: research part dispatched in parallel to manual-researcher (no diagrams.rs/spec edits); spec edits stay after T0165/T0167.

- From T0165 (tasks/T0165-mf-strict-coverage.md Notes): Book gained a strict field; any spec change that alters flagged outcomes must update MF_STRICT and note 4 (en/zh/ja); 242 strict gaps listed in todo.md need a grammar mark by level or a page.
