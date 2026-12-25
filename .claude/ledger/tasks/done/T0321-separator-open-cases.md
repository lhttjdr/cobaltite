---
id: T0321
title: "Literal separators, remaining: GC `1+2`/`1 +2` (cobc reads +2 as a literal), closing quote + opening quote, `&` after a quote, DECIMAL-POINT IS COMMA in the grammar"
owner: grammar-engineer
priority: low
size: M
estimate_h: 2.0
actual_min: 54
progress: 100
state: merged
worktree: ../koopa-rs-t0321-literal-separators-rest
branch: t0321-literal-separators-rest
depends: T0316
claims: crates/cobaltite-grammars/kg/Cobol.kg, CobolPreprocessing.kg, parser tests/dialects.rs, Note 23
evidence: tasks/T0316-separator-operators-quotes.md (Result, Open)
commits: [790994724, 8c9fb6bee]
updated: 2026-12-23 15:26
---

## Brief

Open cases left by T0316: (1) GC: cobc 3.2 rejects `COMPUTE A = 1+2` and `1 +2` because it reads `+2` as a literal anywhere; we accept (expression rule); (2) closing quote directly followed by an opening quote ('A'"B") is unchecked — tokens indistinguishable from continued literal parts; (3) `&` after a closing quote: HRLHLHCLANU014F006 silent on spaces — search other MF manuals/versions before deciding; (4) the grammar does not know DECIMAL-POINT IS COMMA, so `1,2` always parses as a decimal; comma+digit after integers/decimals unchecked; (5) T0307's GC exception for `1.5-2` rests on a `78 VALUE` measurement that proves nothing (cobc accepts any literal list there): re-measure in a context that discriminates. Tests per case citing pages/measurements; Note 23 en/zh/ja; golden full + NIST.

## Time
- 2026-12-23 14:21 → 14:59 grammar-engineer (38 min)
- 2026-12-23 15:10 → 15:26 grammar-engineer (16 min)

## Log

- 2026-12-23 pm: created from T0316 Open.
- 2026-12-23 14:21 grammar-engineer: started in worktree on b87975b2e; reading T0316 Result and CobolPreprocessing.kg.
- 2026-12-23 14:48 grammar-engineer: cobc 3.2 measured (default, mf, ibm, cobol85, acu alike): COMPUTE A = 1+2, 1 +2, C+2, C +2, (C)+2, C+.5, 1.5-2 refused (sign+digits is a literal); 1+ 2, C+C, C + +2 taken; ADD 1.5-2 TO A gives -0.5 and ADD 1.5-.5 gives 1.0 (discriminating re-measure of case 5: two literals); MOVE 'A'"B" TO B refused (two literals), DISPLAY 'A'"B" taken; 'A'&'B' in all 4 spacings taken; H'0A'*2, H'0A'/2, H'0A'-C, H'0A'+C, H'0A'**2, IF H'0A'>C taken; 'A'-'B' taken as concatenation ('AB'), 'A'-1 refused (category); without DPC ADD 1,2 TO A gives 3 (comma = separator), with DPC 1,2 is 1.2 and 1.5 refused.
- 2026-12-23 14:48 grammar-engineer: vendor pages: ACU 8.1.3 2.1.4 p. 2-9 + Arithmetic Expressions p. 6-6; RM 12 Separators p. 6-7, Arithmetic Operators p. 205, Concatenation p. 27; Fujitsu B1WD-3304-05ENZ0 1.2.1 p. 2-3 (& needs spaces), arithmetic rule 4 p. 242; ILE SC09-2539-09 p. 40, p. 228; NonStop 862332-003 p. 58, p. 274; ISO FCD 2001 8.7.1/8.7.3 p. 120; MF MPE/iX 5.0 LR page 6 (& preceded and followed by a space); Hitachi: no base language manual (only 605 extensions, 602 guide), so its report gets limited (exception).
- 2026-12-23 14:48 grammar-engineer: size: case (4) DECIMAL-POINT IS COMMA needs parse state (pre-scan like with_statements: cobaltite-core parse.rs/kept.rs, cobaltite-parser parser.rs, backend parser.rs, grammars base.rs; per program incl. nested), outside claims, est. 3-4 h more: proposing a follow-up task; doing (1)(2)(3)(5) + relayed notes here (remaining ~1.5 h). progress 35 (measurements + evidence of 5 brief items + 3 notes done, code not yet).

- 2026-12-23 14:53 grammar-engineer: grammar done (CobolPreprocessing.kg str/closed/separated/decimal, Cobol.kg expression signedNumber + concatenatedLiteral spacing; base.rs: spaced moved to the preprocessing base so str can use it — base.rs is under T0034's claim (ready-to-merge, this branch builds on it)). parser --test dialects 143/143 on EC2 (4 new tests). Docs: Note 23 en/zh/ja, todo.md 'Separators of literals', evidence.md en/zh/ja. Running check, golden full + NIST, semantics, interp. progress 75.
- 2026-12-23 14:59 grammar-engineer: EC2: cargo check --workspace --tests 0 warnings; COBALTITE_GOLDEN=full --release golden 3/3 + nist 5/5, no Skipped, no expectation changed; semantics + interp all ok (0 FAILED); parser + grammars all ok except diagrams_of_micro_focus (473 failures: 472 window1 "supported only in fixed format" + coverage snapshot) — identical on the base b87975b2e without my changes (stash run, same count, same coverage): pre-existing from T0034, not this task. rules manual_pages 3/3.
- 2026-12-23 14:59 grammar-engineer: committed 790994724. state review; progress 85 (7 of 8 items: brief 1, 2, 3, 5 and relayed notes 1-3; brief 4 left as a follow-up).

- 2026-12-23 15:10 grammar-engineer: PM review: Hitachi stays reported until a page says otherwise; search itpfdoc; tests for column-72 "" and floating continuation; merge t0034 91f31065e first.
- 2026-12-23 15:26 grammar-engineer: merged t0034 91f31065e (evidence.md append conflicts, both kept). Hitachi reported again everywhere: 3021-3-605-60 はじめに says COBOL2002 supports the main functions of ISO/IEC 1989:2002; 標準仕様編 not on itpfdoc (604 INDEX 00-99, PDF 00-60 all 404; 600/601/603/605 found), recorded in evidence.md en/zh/ja. signedNumber made a mark of no dialect (non-strict still takes C -3, as cobaltite-interp signs_in_lists pins). Continuation tests added (open literal, column-72 '', floating 'ABC '-). EC2: parser 19/19 binaries ok (diagrams green after the merge), golden full 3/3 + NIST 5/5 no Skipped, semantics+interp 55/55 ok, check 0 warnings. Commit 8c9fb6bee. progress 90 (case 4 open).
## Result

- 790994724 (branch t0321-literal-separators-rest, on b87975b2e):
  - Cobol.kg: binary +/- followed directly by digits (signedNumber) refused in all dialects but Hitachi (MF HRLHLPDF603S001, ISO 2002 8.7.1, IBM 6.4 p. 267, ACU p. 6-6, RM p. 205, Fujitsu p. 242, ILE p. 228, NonStop p. 274; cobc: GC refuses 1+2, 1 +2, C+2, B(C+1:2)). concatenatedLiteral needs spaces around & (MF MPE/iX 5.0 LR p. 6 + HRLHLHCLANU904, ISO 2002 8.7.3, Fujitsu 1.2.1 p. 3, RM p. 6-7/27); GC + Hitachi exception.
  - CobolPreprocessing.kg: str continuation parts need skipped text before them (`spaced`), so 'A'"B" is two literals (refused but GC/Hitachi; MOVE 'A'"B" TO B refused everywhere, as cobc); STRING added to goesOnAfterQuote; unreachable ('=' %not '=') removed, pinned by REPLACE =='A'== test; GC exception after decimal re-measured with ADD 1.5-2 (-0.5) and extended to -.5 (+ integer 1-.5); (8c9fb6bee: Hitachi reported in all cases by ISO 2002, per 3021-3-605-60 はじめに; signedNumber a mark of no dialect).
  - base.rs: native `spaced` moved from define_cobol_base to define_cobol_preprocessing_base (needed by str in both grammars). Outside my listed claims; inside T0034's crates/cobaltite-grammars/** (ready-to-merge; this branch builds on it).
  - Tests (parser tests/dialects.rs): new a_sign_with_digits_after_it_is_no_operator, a_closing_quote_ends_at_a_separator (incl. fixed-format continuation, per-operator H'0A' cases, X'41'TO, N'A'TO), a_concatenation_operator_has_spaces_around_it; updated a_numeric_literal_ends_at_a_separator (ADD instead of 78 VALUE) and an_operator_or_a_quote_is_no_separator (Hitachi unmarked, vendor pages).
- 8c9fb6bee (merge of t0034 91f31065e + review fixes): Hitachi reported in every separator case (ISO 2002 via 3021-3-605-60 はじめに; itpfdoc search in evidence.md); signedNumber is a mark of no dialect (strict reports everywhere, non-strict takes it as Koopa did); concatenation and quote exceptions GC only; continuation tests (fixed open literal, column-72 two quotes, floating 'ABC '-).
- Tests (8c9fb6bee): all of -p cobaltite-parser ok (dialects 144), golden full 3/3 + NIST 5/5, semantics + interp 55 binaries ok, check 0 warnings.
- Docs: Note 23 en/zh/ja rewritten tail (cases, vendor pages, cobc table, open list); todo.md new "Separators of literals"; evidence.md en/zh/ja new section. compatibility.md unchanged: strict-mode refusals and a Hitachi narrowing, no support change, no manual added.
- Diagram overview: no spec or list changed, not regenerated.
- Open (in todo.md): (4) DECIMAL-POINT IS COMMA in the grammar — needs a pre-scan of each program's clause (cobaltite-core parse.rs/kept.rs, cobaltite-parser parser.rs, backend parser.rs, grammars base.rs/dialects.rs), est. 3-4 h, suggest a new task; cobc '-' concatenation after a quote ('A'-'B'); GC E(C+1) is two subscripts for cobc; no report for an operator right after a name (C+C).

## Notes for others
- 2026-12-23 11:51 pm: relayed from T0316 review (tasks/T0316-*.md): (1) goesOnAfterQuote in CobolPreprocessing.kg:335: no test per value for - * / > right after a closing quote (`'A'-1`, `'A'*2`, `'A'>B`), and the (= %not =) exception looks unreachable: test or remove; (2) prefixed literals X'41'TO, N'A'TO lack own cases; (3) strict mode now also reports for ACU, RM, Fujitsu, Hitachi on MF + ISO 1989:1985 4.2.1 evidence only: find each vendor page or limit the report.
- 2026-12-23 14:20 pm: dispatched from t0034-mf-window1-checks b87975b2e (ready-to-merge, batch 228).
- 2026-12-23 14:59 grammar-engineer → PM: (a) T0034 b87975b2e is red: `cargo test -p cobaltite-parser --test diagrams diagrams_of_micro_focus` fails with 473 failures (472 BKUIUIWNSY01IMG sentences "window syntax is supported only in fixed format, not in free format", plus the note 7 coverage snapshot), measured on the base without T0321's changes. Batch 228 should not merge it as is; T0321 inherits it. (b) base.rs (`spaced` moved) is outside T0321's claims, in T0034's. (c) Case 4 (DECIMAL-POINT IS COMMA) wants its own task, see Result.
- 2026-12-23 15:00 pm: base T0034 is red (diagrams test); merge the T0034 fix before batching.
- 2026-12-23 15:00 pm: 790994724 verified; base.rs edit accepted; to rules-reviewer; must merge the T0034 fix before batching; case 4 -> T0341.
- 2026-12-23 15:05 pm: T0034 fix is 91f31065e (contains main 1f379949a); merge it before batching.
- 2026-12-23 15:09 pm: review passed; decision: Hitachi stays reported in every case until a page says otherwise (web search itpfdoc), continuation tests added; merge T0034 91f31065e first. Sent back.
- 2026-12-23 15:27 pm: 8c9fb6bee verified (all parser binaries, golden full, semantics+interp green); Hitachi via ISO 2002 per 3021-3-605-60 preface; ready-to-merge (contains T0034 91f31065e). Case 4 is T0341; base.rs accepted.
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
