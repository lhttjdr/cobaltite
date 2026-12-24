---
id: T0410
title: "Parenthesized non-numeric operand and STRING INTO non-alphanumeric: page-citing refusals, registered points, dialect rule for STRING"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 38
progress: 100
started: 2026-12-25 02:06
state: merged
updated: 2026-12-25 02:45
finished: 2026-12-25 02:49
commits: [181de7a7b, ad796c346]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0410-paren-string
branch: t0410-paren-string
depends: T0407 (condition positions in the same reader), batch 242 (Unspecified.java)
claims: crates/cobaltite-ir/src/strings.rs (~515), the relation-condition operand check, crates/cobaltite-rules/unspecified/*.toml, generated Unspecified.java, docs (evidence README, unspecified-behaviour, semantic rules) en/zh/ja
---

## Brief

From T0406 (tasks/T0406-mf-paren-operand-string-numeric.md, Result with page IDs and test list (1)a–c, (2)a–e):
1. `IF (A OF T1) NOT = (B OF T2)` with alphanumeric operands: MF (ED 2.1–2.3U2 HRLHLHPDF60A / ja HRLHLHDPF608, HRLHLPDF603; VC 12.0) and ISO 1985/2002 make a parenthesized operand an arithmetic expression, which must be numeric; only a parenthesized nonnumeric literal is allowed (OSVS/VSC2). Keep the refusal but make the message say this with the pages, and register "a program that breaks this syntax rule: what the compiler does is not stated" as an unspecified point (default refuse; unguaranteed: compare as if the parentheses were absent, with WARN; measured: GnuCOBOL for GC dialects only).
2. STRING INTO a non-alphanumeric item (PIC 9 display): MF NE 3.0–VC 12.0 (ED 2.3 ja HRLHLHPDFC07 rule 3) require an elementary alphanumeric item → for MF the same treatment as 1 (page-citing message + registered point; unguaranteed: move as alphanumeric to alphanumeric). For ISO 1985/2002, IBM Enterprise COBOL 4.2 and GC dialects the refusal at strings.rs:515-517 is a defect: accept DISPLAY/national receivers that are not edited, JUSTIFIED or reference-modified, characters moved as alphanumeric (GnuCOBOL 3.2 measured: "12" "34" INTO 9(010) VALUE 0 → 1234000000).
Tests per T0406 Result, each naming the page; every refusal reached by a program at default and non-default level. Docs en/zh/ja, compatibility rows, search record into docs/evidence/README.md.

## Time
- 2026-12-25 02:06 → 02:38 runtime-engineer (32 min)
- 2026-12-25 02:43 → 02:49 runtime-engineer (6 min)
- 2026-12-25 02:39 → 02:45 reviewer (6 min, review)

## Log

- 2026-12-25 pm: created from T0406 Result; starts after T0407 and batch 242.
- 2026-12-25 02:06 runtime-engineer: started; read brief, T0406 Result.
- 2026-12-25 02:30 runtime-engineer: PM note: MF point registration held until T0412 reports; doing STRING receiver rule (ISO/IBM/GC), T0407-review items, page-citing messages. cobc 3.2 measured (all -std): STRING "12" "34" INTO 9(10) VALUE 0 -> 1234000000; S9(4) VALUE -1 <- "12" -> bytes 120J; cobc also accepts Z(5)9, JUSTIFIED and COMP receivers and writes raw bytes (left-justified, binary 0x3132) -> kept refused (ISO VI-131 rule 4), noted as open.
- 2026-12-25 02:33 runtime-engineer: PM: T0412 done (no MF page settles (a)/(b); HRERRHSERR01) -> MF points UDT001/UDT002 registered as briefed (data.toml, own area). GnuCOBOL (a) measured: (A OF R) NOT = (B OF R), (X)=(Y), (X)='AB', (Z)=N, (Z)=12 all as without parentheses (-std default/mf/ibm/cobol85) -> GC rule, not a point (docs: GnuCOBOL measurements are rules).
- 2026-12-25 02:38 runtime-engineer: commit 181de7a7b; EC2 green: check 0 warnings; ir; interp programs 71/71, micro_focus 167/167 (4 ignored), micro_focus_dbcs 44/44; rules unspecified 19/19, manual_pages 3/3; cli copy_positions 3/3, json 20/20, unspecified 4/4; java unspecified 2/2, programs 34/34. Progress 100 (all brief items + review nits done).

- 2026-12-25 02:44 reviewer: review of 3b9568633..181de7a7b: PASS with nits, no must-fix. Checked: IBM 4.2 LR "Arithmetic expressions" starts p.269, the numeric-identifier sentence is on p.270 (ok); STRING rules p.462 (ok); ANSI 85 VI-51 6.2.1, VI-54 6.3.1.1, VI-131 6.25.3 rules 2-4 (ok); UDT001/UDT002 reached at their place (default, UDT=/code/global unguaranteed, measured; nothing run); GC rule rests on the cobc 3.2 measurement recorded in the evidence README; Unspecified.java 6 rows match data.toml; zh/ja changed, CJK spacing ok; Java row ✔→◐ justified. Reader structural arms (conditions.rs ~525-548) are pre-existing places, only moved: not a T0410 regression, not blocking; per testing.md they should become an internal error (an Err saying internal error, with a comment; not unreachable!, island-parser trees) in one sweep, PM to decide. Nits: (1) EVALUATE subject and WHEN object "(X)" (subject(), selection() relation) bypass parenthesized_operand: message without pages, GC not accepted as for IF; (2) docs/unspecified-inventory.tsv proposes UDT001/UDT002 for other places (NOZWB, FUNCTION level): collides with the registered codes (as UDI007 already does); (3) GC edited/JUSTIFIED/binary STRING receivers (measured) are open only in the ledger, not in docs/todo.md; (4) is_display_number also takes USAGE NATIONAL numbers, for ISO:1985 and for MF UDT002 whose text says USAGE DISPLAY.
- 2026-12-25 02:49 runtime-engineer: review nits: codes UDT001/002 -> UDT042/UDT043 (inventory proposes UDT001-041); NATIONAL number receivers only for ISO 2002/IBM/GC (not ISO 1985, not MF point), IBM national test; GnuCOBOL edited/JUSTIFIED/binary receivers -> docs/todo.md. ad796c346; EC2 green: check 0 warnings, interp micro_focus 167, dbcs 44, programs 71, rules unspecified 19 + manual_pages 3, cli copy_positions 3 + unspecified 4, java unspecified 2 + programs 34.

## Result
Commits 181de7a7b, ad796c346 on t0410-paren-string (from T0407 tip 3b9568633). Points renumbered UDT042 (parenthesized operand) and UDT043 (STRING into number); UDT001/UDT002 in the lines below read as UDT042/UDT043.

- (1) Parenthesized non-numeric identifier operand (`conditions.rs` `parenthesized_operand`): refused at the operand with the dialect's pages — MF HRLHLPDF603 + HRLHLHPDF60A, ISO:1985 VI-51/VI-54, ISO:2002+ FCD 2001 8.8.1/8.8.4.1.1.1, IBM 4.2 p. 270, other dialects "looked up only in MF, ISO, IBM, GnuCOBOL". MF: point UDT001 (default refuse; unguaranteed compares as without parentheses + notice; measured refused: no MF source). GC: accepted as without parentheses (cobc 3.2 measured, a rule). Numeric in parentheses unchanged.
- (2) STRING receiver (`strings.rs` `string_receiver`): number of USAGE DISPLAY/NATIONAL accepted for ISO, IBM, GC (bytes as alphanumeric, rest kept: 1234000000, -1201); MF: point UDT002 (unguaranteed moves as ISO). Edited/JUSTIFIED/binary refused in every dialect with its page (error at the INTO operand). Java refuses STRING into a number (compat Java row ✔→◐).
- (3) T0407 nits: WHEN-object comparison errors told at the operand (range second operand); Reader structural `unsupported` now at the item (Open's node / object / subject / relation), not at condition start — no program reaches these (grammar), so no test; DBCS flag of an EVALUATE subject kept in partial expressions (`condition_about` takes (Value, bool)).
- Notices: Lowerer.notices + `Lowerer::decide(code, place)` for compile-time points.
- Tests: micro_focus.rs `string_into_a_number_is_refused`, `alphanumeric_items_in_parentheses_are_refused` (default, UDT=/code/global unguaranteed, measured, nothing run); programs.rs `string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07`, `alphanumeric_item_in_parentheses_by_dialect_vi_51`; micro_focus_dbcs.rs `dbcs_literal_subject_in_a_partial_expression_hrlhlhpdf903`; cli copy_positions `operand_errors_are_told_at_the_operand_hrlhlhpdf903`; java programs `what_is_refused` line.
- Docs en/zh/ja: unspecified-behaviour (table, count 220, UDT notes), compatibility-notes Note 22, compatibility Java row, evidence README section `mf-syntax-rule-violations-t0412` (T0406 + T0412 search records, cobc measurements). Unspecified.java regenerated (+6 lines).
- Open: GnuCOBOL also accepts edited/JUSTIFIED/binary STRING receivers (raw bytes, left-justified; measured) — still refused for GC (ISO 2002 rule 4); could become GC rules later. Reference-modified alphanumeric STRING receivers stay accepted in every dialect (ISO rule 3 forbids; untouched, pre-existing). docs/unspecified-behaviour.md line 5 count (220) will conflict with T0408's USQ point: take both increments.

## Notes for others
- 2026-12-25 02:06 pm: dispatched from t0407 tip 3b9568633 (T0407 ready-to-merge). Added from T0407 review nit 2: errors in EVALUATE WHEN objects told at the start of the object, unsupported(self.node) at the condition start, and an EVALUATE-abbreviated subject losing its DBCS flag (`subject.map(|s| (s, false))` in conditions.rs) — fix with tests.
- 2026-12-25 02:39 pm: verified 181de7a7b; review dispatched.
- 2026-12-25 02:44 pm: review pass; quick fixes before merge: colliding UDT codes, NATIONAL vs DISPLAY, todo entry. EVALUATE (X) + structural refusals -> T0418.
- 2026-12-25 02:49 pm: verified ad796c346 (UDT042/UDT043, NATIONAL per page, todo); ready-to-merge (batch 243).
- 2026-12-25 03:06 pm: merged in batch 243, main be5c393f4 (3256 passed, golden 3/3, NIST same, oracle 84, mq 21).
