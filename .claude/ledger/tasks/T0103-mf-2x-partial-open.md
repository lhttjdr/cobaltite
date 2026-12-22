---
id: T0103
title: "MF 2.1–2.3: grammar marks for the 16 syntaxes in PARTIAL_OPEN (485 checks)"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 6
actual_min: 38
progress: 20
started: 2026-12-22 07:14
finished:
worktree: ../koopa-rs-t0103-mf-2x-marks
branch: t0103-mf-2x-marks
branch:
depends: [T0102]
claims: [crates/cobaltite-grammars/kg MF strict marks before 3.0, crates/cobaltite-parser/tests/diagrams.rs PARTIAL_OPEN MF_COVERAGE MF_STRICT, MF 2.x specs, docs compatibility-notes.md micro-focus-2x, syntax-diagrams overview]
  - crates/cobaltite-grammars/**
  - crates/cobaltite-parser/tests/diagrams.rs (PARTIAL_OPEN)
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-22 07:54
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). Emptying PARTIAL_OPEN fails 485 checks over 16 syntaxes: add the grammar marks (strict mode before 3.0) with page sources until it can be emptied; if a syntax cannot be marked, say why in a known line with its page. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 07:14 → 07:32 grammar-engineer (18 min)
- 2026-12-22 07:34 → 07:54 manual-researcher (20 min)

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)
- 2026-12-22 07:14 grammar-engineer: started in worktree on f5f0d68cf; registered ec2.md; first diagnostic run (PARTIAL_OPEN emptied) failed: SSH timed out, box gone (~07:13). PM: no new box; ec2.md line removed; diagrams.rs restored (PARTIAL_OPEN unchanged).
- 2026-12-22 07:20 analysis of the 47 families (specs read; plan below). Mechanism: a check at MF:16/17/18 is carried by an MF:19 known: line of the same sentence (carry_known), so only syntax made by a 4.0 (or 2.3) spec and not by the @3.0 (or @2.1-2.2U2) spec, or by before: flagged, needs a mark or a known: line naming MF:16..18. Partial levels are not in MF_STRICT (only levels of non-partial versions), so MF_STRICT moves only if a mark changes outcomes at 19+ (none of the marks below should).
- 2026-12-22 07:31 UNCOMMITTED, UNTESTED marks in the worktree (git diff: Cobol.kg, Directives.kg, dialects.rs +1 test micro_focus_2x_later_syntax_by_level):
  - MF<19: $REGION/$END-REGION (Directives.kg; C858519F), DBCS/KANJI/JAPANESE class (was MF<18; PM decision 2.3U1 -> flagged at 18; 30277FCB), ACCEPT FROM DATE-AND-TIME/DAY-AND-TIME (2C833D31; not in NE 3.0/3.1, OC 4.1 lrpdf8 either), ACCEPT FROM ENVIRONMENT format 6 (8DFE6307), CHAIN ON EXCEPTION/OVERFLOW (0A73140E), CONTAINS expression (8A3CA9A1), [x:y] refmod (9B718B40), PROP/PROPERTY initializers (D98D505C, 0DF76551).
  - MF<18: SERIALIZABLE (FCE41781), SET ... = (EB68BB01 2.3 has =, 2.1-2.2U2 TO alone; also setSizes).
- 2026-12-22 07:32 stopped: blocked, waiting for EC2. Left to run (ec2.sh t0103-mf-2x-marks), in this order:
  1. cargo test --locked -p cobaltite-parser --test dialects micro_focus_2x_later_syntax_by_level (and the whole dialects binary) -> fix marks that fall back to another parse (DATE-AND-TIME as mnemonic name, CHAIN phrase skipped silently, PROP as a name).
  2. Diagnostic: PARTIAL_OPEN emptied locally (not committed), cargo test -p cobaltite-parser --test diagrams diagrams_of_micro_focus -- --nocapture > failures; the failure lines give the exact sentence texts needed for known: lines.
  3. Per family, from the failures: mark or known: line (MF:16,MF:17,MF:18 flagged (sourced) | page), then remove the family from PARTIAL_OPEN; rerun diagrams (all 10), dialects, rules manual_pages; MF_STRICT/MF_COVERAGE must not move (explain if they do).
  4. Then grammar-wide: COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden --no-fail-fast; -p cobaltite-semantics -p cobaltite-interp; cargo check --locked --workspace --tests (0 warnings); overview COBALTITE_WRITE_OVERVIEW=1 ... syntax_diagram_overview; docs en/zh/ja (compatibility-notes.md micro-focus-2x PARTIAL_OPEN count, compatibility.md note 4); commit.
- Plan for the remaining families (decided from the specs; needs the run for sentence texts):
  - known: (sourced), not markable (a page of 2.x has the syntax under another heading or dialect): POSITION in AT of HRLHLHPDF804/805/821/822 (RM chapter of 2.1-2.3, HRLHLHDRMF06IMG/GUID-279929B9, has POSITION in ACCEPT/DISPLAY; a level mark would break those specs); RECORD DELIMITER LINE-SEQUENTIAL/BINARY-SEQUENTIAL of B06EF9E6 (HRLHLHPDF209 of 2.1: RECORD DELIMITER IS implementor-name, documentary); 78 entries with VALUE but no type of DFCD0020 (native format 4 of HRLHLHPDF402 at every level; only 78 without VALUE and type can be marked); BINARY(n)/COMP-4(n)/COMP-5(n) of 2A637728 at 18 (RM chapter of 2.3, GUID-19C46888); SET = at 18 for the LR families 7E83ECBD, C49355E8, 924AD690, CAD90412 (GUID-EB68BB01 of 2.3); NUMERIC SIGN TRAILING without SEPARATE (120E9C49; HRLHLHPDF205 has it optional); BEFE7D3F USAGE BINARY/COMP-3/4/5 (LR USAGE of 2.1); 5654E958/HRLHLHPDF605 [IS], NOT before >= and EQUALS (text of HRLHLHPDF60A of 2.1); 279929B9/HRLHLHDRMF07 RM chapter extras (DIALECT"RM", refused lines exist).
  - marks still to write: COMP(n) and BIT (2A637728, MF<19); SET CONTENT with identifiers (924AD690, MF<19); SET UP/DOWN with ADDRESS OF (HRLHLHPDFC11, MF<19); several procedure pointers before TO (HRLHLHPDFC14, MF<19; ENTRY literal vs integer: known: line, lrpdfc14 integer-1 looks like a drawing slip, check the 2.1 English text); CALL BY CONTENT/VALUE arithmetic-expression (53ED6D97, MF<19); INVOKE without OF/IS after ADDRESS/LENGTH/SIZE (HRLHLHPDF922, MF<19); JVM collection statements with INVALID KEY/END-x/literal key/list VALUE/list FROM (129A6E5F, 7FC564F6, 81641E74, C13D0E12; MF<18 on the tail after the collection KEY phrase); constructor chained-constructor/statement-block (123C80FB, MF<18); ITERATOR-ID access modifier and attribute clause (ITERATORID2010IMG, MF<18); method header (E8D2C1D1: signature 2.2U1 by Cumulative Changes pp. 87-88 vs picture, FOR interface 18, the 3.0 extras 19).
  - needs research before a decision: PERFORM format 3 KEY/VALUE (grammar dates them at 16 by createStatement; LR picture of 2.x lacks them: 4FAFD785); READ format 1/4/5 order of AT END/NOT AT END and INVALID/NOT INVALID (HRLHLHPDFB06/B09/B10: ED lrpdfb06 vs VC 3.0 bytes, both at 19); C7FFE7AA line sequential RECORD DELIMITER; 5A2A8882 (no syntax difference seen in the specs; see the run); DAF10DD2 EQUAL/EQUALS/boolean function (2.1 text silent).
  - estimate of the rest: about 5 h with the box (first run 0.5 h, families 3.5 h, grammar-wide tests and docs 1 h).

- 2026-12-22 07:54 manual-researcher: research of the open families done (section "Research for open families"): English-build pictures of ED 2.1-2.3 found on amc ED21-ED23; verdicts changed for C11, C14, 924AD690, 2C833D31 (MF<17), 2A637728 (BIT not later, (n) MF<18), 120E9C49 (refuted known:, MF<18), 5654E958 NOT >= (refuted known:, MF<19); 63 pictures into reference/ with README rows 88-89 and SHA256SUMS lines, not committed; evidence.md record still to write (docs were out of scope).

## Research for open families

manual-researcher, 2026-12-22 07:34-07:54. Levels: 2.1, 2.2 = MF:16; 2.2U1 = 17; 2.2U2, 2.3 = 18; 3.0, 4.0 = 19.

Key finding: the amc sites ED21 to ED23 (`https://www.amc.rocketsoftware.co.jp/manuals/<ED>/html/<picture>`) still hold the pictures of the English build of each version, which the Wayback Machine lacks. The Japanese pages there draw `lrpdf*.gif`; the English page of the same name was overwritten (some keep the English `<title>`, e.g. ED23 HRLHLHPDF801 "The ACCEPT Statement", ED23 HRLHLHPDFB02 "The READ Statement" over the Japanese RAISE page). English 2.1 pages in reference/micro-focus/enterprise-developer-2.1-en name the `.gif`/GUID names directly (page = citation). For 2.2U1/2.2U2/2.3 the picture is dated by the site it is on, not by a page we can read: a picture name that first appears on ED22U1 / ED22U2 / ED23 is taken as that version's English drawing (inference; state it so in the known:/mark comments). Downloaded copies: reference/README.md rows 88-89 (63 files, SHA256SUMS lines added, NOT committed).

Per family (verdict | evidence):

- GUID-4FAFD785 PERFORM format 3 KEY/VALUE (needs research): accepted from MF:18, flag before 18 (mark MF<18 on KEY/VALUE, local-name AS, USING). 2.1: English HRLHLHPDFB01 names GUID-70A5E06D (2.1-en, "PERFORM VARYING identifier-8 THROUGH identifier-9" only; same bytes ED21-ED22U2); ja HRLHLHPDFB01 lrpdfb18 2.1-2.3. 2.2U2: English page GUID-FF194F09 (local enterprise-developer-2.2-u2-ja, linked from HRLHLHDSNI01U949 EXIT PERFORM) names GUID-4FAFD785, ED22U2 bytes 8ea7aa57 draw VARYING {KEY|VALUE}{identifier-8|local-declaration}... THROUGH and USING local name AS type-specifier = expression. 2.3: same page, picture = bytes of 4.0 (f12b72f3). The @3.0 spec comment "2.1 to 2.3: lrpdfb18" is incomplete: add 2.2U2/2.3 page. Cumulative Changes VC for VS 10.0 p. 90 ("What was New in Visual COBOL 2.0"): inline iterator declaration in PERFORM and DICTIONARY iteration, KEY/VALUE not named.
- HRLHLHPDFB06/B09/B10 READ order AT END/NOT AT END, INVALID/NOT INVALID (needs research): fixed order at 16-17 (English 2.1 HRLHLHPDFB02 names HRLHLHPDFB06/09/10IMG-low.gif: AT END then box ANS85 [NOT AT END][END-READ]); free order {| |} from 18: ED22U2 .png (drawn again, double bars) and ED23 .png = bytes of VC 3.0 (469d4db9, 611e0537, 98300d8a). Verdict: mark MF<18 for the reversed order (or MF<19 if a page reference is demanded; no readable 2.2U2/2.3 page names the .png).
- GUID-C7FFE7AA line sequential RECORD DELIMITER (needs research): flag before 18. English 2.1 HRLHLHPDF209 names HRLHLHPDF207IMG (no RECORD DELIMITER in format 2; same bytes ED21-ED22U2); ED23 GUID-C7FFE7AA = bytes of 4.0 (81717f36) with RECORD DELIMITER boxed ANS85.
- GUID-5A2A8882 SET condition TO TRUE/FALSE (needs research): the difference is the boxes, not the words. English 2.1 HRLHLHPDFC03 names HRLHLHPDFC09IMG.gif: FALSE boxed MF, the outer ellipsis boxed MF, the whole ANS85 (as lrpdfc09). ED22U2 .png: FALSE unboxed, the repeat group boxed MF ANS85; ED23 .png = bytes of VC 4.0 (1549a9ac): FALSE unboxed, repeat boxed MF NET JVM. So FLAG on FALSE: as @3.0 at 16-17, as 4.0 from 18.
- GUID-DAF10DD2 COMPUTE format 2 boolean, EQUALS (needs research): flag before 18. English 2.1 HRLHLHPDF809 names only HRLHLHPDF816IMG.gif (format 1, EQUAL alone boxed OSVS VSC2 MF, no EQUALS, no boolean format). ED22U2: GUID-DAF10DD2 (local, 1bdc81f7) COMPUTE {identifier-2}... {EQUAL|EQUALS (MF)|=} boolean-expression; HRLHLHPDF816IMG.png adds EQUALS to format 1. ED23: DAF10DD2 = bytes of 3.0/4.0 (157f19ae) adds boolean-function; 816 .png adds numeric-function, integer-function. So EQUALS (both formats), boolean COMPUTE, boolean-function: from 18.
- HRLHLHPDF804/805/821/822 POSITION in AT (known: planned): English 2.1 gifs (HRLHLHPDF801 / DISPLAY page) have no POSITION, same bytes through ED22U2; ED23 .png = bytes of VC 4.0 (a27d3fa3, 346208cb, 472ae9db, 1f94fcc5) with POSITION. So by the pictures: accepted from 18. The known: route stays valid for the grammar reason: RM chapter HRLHLHDRMF01U915 of English 2.1 names HRLHLHDRMF06IMG-low.png (ACCEPT ... [LINE ...][POSITION {identifier-4|literal-3}]), now in 2.1-en. Prefer a mark MF<18 if POSITION in AT can be told from the RM POSITION phrase.
- HRLHLHPDF922 INVOKE without OF/IS (mark MF<19 planned): confirmed. English 2.1 HRLHLHPDF90D's HRLHLHPDF922IMG.gif underlines OF after ADDRESS and LENGTH; ED23 has the same gif bytes (e5551d47). Flag before 19.
- HRLHLHPDFC11 SET UP/DOWN ADDRESS OF (planned MF<19): change to MF<18. English 2.1 C11 gif and ED22U2 .png: no ADDRESS OF, LENGTH OF without parentheses; ED23 .png = bytes of 4.0 (f6257314) with ADDRESS OF identifier-2 and ( LENGTH OF identifier-4 ).
- HRLHLHPDFC14 several procedure pointers (planned MF<19): change to MF<18. English 2.1 C14 gif: one pointer, ENTRY {identifier-8 | literal-1}; ED22U2 .png already {procedure-pointer-name-1}...; ED23 = bytes of 4.0. ENTRY literal-1 at every level: English 2.1 draws literal-1, so lrpdfc14 integer-1 is a drawing slip (known: line with page HRLHLHPDFC03 of 2.1-en).
- GUID-924AD690 SET CONTENT with identifiers (planned MF<19): change to MF<18. English 2.1 (2.1-en HRLHLHPDFC03 names it; ED21-ED22U2 bytes 56b77709): SET CONTENT OF identifier-14 TO ( {literal-2}... ); ED23 = bytes of 4.0 (03a4cfb7): {TO|=} ( {identifier-15|literal-2}... ).
- GUID-7E83ECBD, C49355E8, CAD90412 (SET = and, for CAD90412, several receiving items): known: at 18 confirmed and extended. English 2.1 pictures (named by 2.1-en HRLHLHPDFC03; bytes 8a4f7806, d52b03b5, 8de79724) = the @3.0 specs (TO only; CAD90412 one receiver, ellipsis on the values). ED23 = bytes of 4.0 (2a179ab5, 5ca6ffea, ccf0f6f4). Also GUID-EB68BB01 (JVM SET, GUID-F54BF74D): 2.1-2.2U2 dd6706ea, 2.3 = 3.0 bytes 3e420d02, as planned. So "=" and CAD90412's receiving-item ellipsis: from 18.
- GUID-2A637728 USAGE: BIT is NOT later syntax: English 2.1 HRLHLHPDF40Q names GUID-BA7A2ACD (now in 2.1-en; ED21-ED22U2 939e168a) which draws BIT unboxed, JVM icons, no (integer-1). Drop the planned BIT mark. (integer-1) after BINARY, COMP/COMPUTATIONAL, COMP-4, COMP-5: ED23 BA7A2ACD = bytes of 4.0 (f007e161) has all four, boxed MF; also RM GUID-19C46888 of 2.3 (HRLHLHDRMF01U909, local) BINARY(n), COMP-4(n), COMP-5(n). So COMP(n) too: mark MF<18 (not MF<19).
- GUID-2C833D31 ACCEPT FROM DATE-AND-TIME / DAY-AND-TIME (planned MF<19): change to MF<17. English 2.1 HRLHLHPDF801 names HRLHLHPDF802IMG.gif: DATE, DAY, DAY-OF-WEEK, TIME only (same bytes ED22U1). ED22U1 and ED22U2 GUID-2C833D31 (80ab0e6b, first on ED22U1) draw DATE-AND-TIME and DAY-AND-TIME; ED23 = bytes of 4.0 (c262f9b3).
- GUID-53ED6D97 CALL BY CONTENT/VALUE arithmetic-expression (planned MF<19): keep MF<19 for format 1; no English format 1 picture found (HRLHLHPDF810IMG-low.png: 404 on ED21-ED23, no Wayback capture; GUID-53ED6D97 404 on ED21-ED23). Note: format 2 (program-prototype) of English 2.1, GUID-9F089CA6 on HRLHLHPDF804, draws BY CONTENT/BY VALUE arithmetic-expression-1 already in 2.1, so a known: line citing it is the alternative if the grammar shares the USING list.
- GUID-0A73140E CHAIN ON EXCEPTION/OVERFLOW (planned MF<19): confirmed. English 2.1 HRLHLHPDF806 names HRLHLHPDF812IMG.gif, no ON EXCEPTION/OVERFLOW; same gif bytes on ED23 (ccc44d0f); GUID-0A73140E 404 on ED21-ED23.
- GUID-B06EF9E6 RM RECORD DELIMITER LINE-SEQUENTIAL/BINARY-SEQUENTIAL (known: planned): the RM page GUID-C343BC7C exists in 2.3 (local enterprise-developer-2.3-ja, picture = bytes of 3.0, 7afb3de3): spec versions should name 2.3; 404 on ED21, ED22U2. At 16-17 the words are only the character-string of RECORD DELIMITER IS {STANDARD-1 | character-string} of format 1 (English 2.1 HRLHLHPDF206IMG, box ANS85; HRLHLHPDF209 "The RECORD DELIMITER clause is documentary only"). Known: with that reason confirmed; no "implementor-name" wording in 2.1 (the picture says character-string).
- GUID-DFCD0020 level 78 with VALUE but no type (known: planned): confirmed. English 2.1 HRLHLHPDF402 names HRLHLHPDF310IMG (2.1-en): "78 constant-name VALUE IS {literal-5|NEXT|START OF|LENGTH OF} ...", box MF.
- GUID-120E9C49 RM NUMERIC SIGN IS TRAILING without SEPARATE (known: planned): REFUTED. 2.1-2.2U2 RM page HRLHLHDRMF01U908 names HRLHLHDRMF04IMG.gif "NUMERIC SIGN IS TRAILING SEPARATE" (SEPARATE underlined, required); English 2.1 SPECIAL-NAMES GUID-E680C92B (2.1-en) "NUMERIC SIGN IS TRAILING SEPARATE", box MF, SEPARATE required. 2.3 HRLHLHDRMF01U908 (local) names GUID-120E9C49 = bytes of 3.0 (0ee1db92). Verdict: spec versions 2.3, 3.0-12.0; flag before 18 (mark MF<18), not known:.
- GUID-BEFE7D3F RM USAGE BINARY/COMP-3/4/5 (known: planned): confirmed for the reason given. RM USAGE of 2.1 (HRLHLHDRMF01U909, HRLHLHDRMF05IMG.gif, local 2.1-ja) lists only COMP-1, COMP-6, COMP; BINARY, COMP-3, COMP-4, COMP-5 are in the LR USAGE of 2.1 (GUID-BA7A2ACD, boxed ANS85 / OSVS VSC2 MF).
- GUID-5654E958 / HRLHLHPDF605 [IS], NOT before >=, NOT EQUALS (known: planned): partly REFUTED. [IS] confirmed (English 2.1 HRLHLHPDF60C names HRLHLHPDF605IMG.gif: IS/ARE optional). NOT before >= / <= and NOT EQUALS / NOT EXCEEDS: not drawn in 2.1 (605 gif: [NOT] only before GREATER/LESS/EQUAL/>/</=; the >= group in an ANS85 box without NOT; EQUALS, EXCEEDS in an MF box without NOT) nor in the operator table of HRLHLHPDF60A (HRLHLHPDF616-623.gif; 619 "IS GREATER THAN OR EQUAL TO / IS >=", 621 "EQUALS" box MF); ED23 605 gif same bytes (d399a093). Text of HRLHLHPDF60A gives only equivalences. Verdict: mark MF<19 for NOT >=, NOT <=, NOT EQUALS, NOT EXCEEDS.
- HRLHLHDRMF07 / GUID-279929B9 RM chapter extras (known: planned): RM pictures of 2.1 confirmed: English 2.1 HRLHLHDRMF01U915/U916 name HRLHLHDRMF06IMG/07IMG-low.png (now in 2.1-en; same bytes ED22U2), ja 2.1 the .gif; 2.3 HRLHLHDRMF01U915 names GUID-279929B9. Not compared syntax-by-syntax with the 3.0 spec (needs the run's sentence list).

Searched without result (record for docs/evidence.md, en/zh/ja, by the owner of the docs change; this task brief forbade doc edits):
- amc ED21-ED23 html: GUID-4FAFD785 404 on ED21, ED22, ED22U1, ED30; GUID-FF194F09 404 on ED21-ED22U1; GUID-70A5E06D 404 on ED23; HRLHLHPDF810IMG-low.png 404 ED21-ED23; GUID-53ED6D97, 0A73140E, 2A637728, 5A2A8882 (.png) 404 ED21-ED23; GUID-C343BC7C and GUID-B06EF9E6 404 on ED21, ED22U2; HRLHLHDRMF04IMG 404 on ED23; ED30/html/* 404 (3.0 is under ED30/Eclipse).
- Wayback: no capture of GUID-70A5E06D (available API) or HRLHLHPDF810IMG (CDX empty), 2026-12-22.
- Cumulative Changes NX to VC for VS 10.0: no date for KEY/VALUE, DATE-AND-TIME, POSITION, EQUALS, ADDRESS OF in SET, line sequential RECORD DELIMITER.

## Result

Blocked 2026-12-22 07:32, waiting for EC2. Nothing committed; work in the worktree is uncommitted and untested (Cobol.kg, Directives.kg, dialects.rs). PARTIAL_OPEN unchanged (47). Left to run and do: Log 07:32 (steps 1-4 and the family plan). progress 20% = marks for 11 of 47 families written plus the plan for all; none verified.

## Notes for others

- 2026-12-22 03:05 pm: note from T0101 (tasks/T0101-mf-2x-jvm-families.md, Notes): six JVM families were added to PARTIAL_OPEN in diagrams.rs (fbdabe4e5; 123C80FB, 129A6E5F, 7FC564F6, 81641E74, C13D0E12, DFCD0020): later syntax at levels 16/17 without an earlier date, needs grammar marks. Branch from fbdabe4e5.

- From T0036 (tasks/T0036-mf-syntax-coverage-cells.md): when removing known: lines from MF specs, update MF_COVERAGE in crates/cobaltite-parser/tests/diagrams.rs, note 7 and the MF Syntax cells (en/zh/ja), or diagrams_of_micro_focus fails.

- From T0165 (tasks/T0165-mf-strict-coverage.md Notes): Book gained a strict field; any spec change that alters flagged outcomes must update MF_STRICT and note 4 (en/zh/ja); 242 strict gaps listed in todo.md need a grammar mark by level or a page.
- 2026-12-22 PM: blocked: waiting for EC2. Re-estimated 3 h → 6 h (47 families, ~5 h left per agent). Research for the 'needs research' families split out to run now without the box (manual-researcher, results into this file's Result). Note: Directives.kg is also changed by T0122 — expect a merge conflict; T0103 merges after T0122.

## PM decision 2026-12-22 (research for open families)

- Verdicts in "Research for open families" are adopted where a readable page of that version names the picture or states the syntax.
- Pictures dated only by the amc site they first appear on (ED22U1/ED22U2/ED23), with no readable page of that version naming them: do not use them to set `accepted from` earlier. Use the later bound (e.g. READ AT END order: flag before 19) and write the site-only evidence in the comment, consistent with the earlier rule that amc-served bytes do not date a drawing.
- Registration of the 63 pictures saved as tasks/T0103-reference-registration.patch (main restored); apply in the T0103 branch.
