---
id: T0103
title: "MF 2.1–2.3: grammar marks for the 16 syntaxes in PARTIAL_OPEN (485 checks)"
owner: grammar-engineer
state: blocked
priority: high
size: L
estimate_h: 6
actual_min: 18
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
updated: 2026-12-22 07:32
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). Emptying PARTIAL_OPEN fails 485 checks over 16 syntaxes: add the grammar marks (strict mode before 3.0) with page sources until it can be emptied; if a syntax cannot be marked, say why in a known line with its page. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 07:14 → 07:32 grammar-engineer (18 min)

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

## Result

Blocked 2026-12-22 07:32, waiting for EC2. Nothing committed; work in the worktree is uncommitted and untested (Cobol.kg, Directives.kg, dialects.rs). PARTIAL_OPEN unchanged (47). Left to run and do: Log 07:32 (steps 1-4 and the family plan). progress 20% = marks for 11 of 47 families written plus the plan for all; none verified.

## Notes for others

- 2026-12-22 03:05 pm: note from T0101 (tasks/T0101-mf-2x-jvm-families.md, Notes): six JVM families were added to PARTIAL_OPEN in diagrams.rs (fbdabe4e5; 123C80FB, 129A6E5F, 7FC564F6, 81641E74, C13D0E12, DFCD0020): later syntax at levels 16/17 without an earlier date, needs grammar marks. Branch from fbdabe4e5.

- From T0036 (tasks/T0036-mf-syntax-coverage-cells.md): when removing known: lines from MF specs, update MF_COVERAGE in crates/cobaltite-parser/tests/diagrams.rs, note 7 and the MF Syntax cells (en/zh/ja), or diagrams_of_micro_focus fails.

- From T0165 (tasks/T0165-mf-strict-coverage.md Notes): Book gained a strict field; any spec change that alters flagged outcomes must update MF_STRICT and note 4 (en/zh/ja); 242 strict gaps listed in todo.md need a grammar mark by level or a page.
- 2026-12-22 PM: blocked: waiting for EC2. Re-estimated 3 h → 6 h (47 families, ~5 h left per agent). Research for the 'needs research' families split out to run now without the box (manual-researcher, results into this file's Result). Note: Directives.kg is also changed by T0122 — expect a merge conflict; T0103 merges after T0122.
