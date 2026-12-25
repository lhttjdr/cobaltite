---
id: T0316
title: "Separator rule: literal followed by + * / = < > or a quote; closing quote without separator (GC exceptions)"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 22
progress: 100
state: merged
worktree: ../koopa-rs-t0316-separator-operators
branch: t0316-separator-operators
depends: T0307, T0310 (all edit Cobol.kg)
claims: crates/cobaltite-grammars/kg/Cobol.kg (literal delimiting), parser tests/dialects.rs, docs/compatibility-notes.md Note 23
evidence: tasks/T0307-literal-separator-rest.md (Result, Open); cobc 3.2 accepts 1*2, 1'A', 'AB'TO and rejects 1.5+2
commits: [62107eb84]
updated: 2026-12-23 11:43
---

## Brief

The last two cases of the separator rule after T0017/T0307: a literal directly followed by + * / = < > or an opening quote, and a closing quote with no separator after it. MF/ISO manuals (HRLHLHCLANU904/905, HRLHLHCLANU014F002) require a separator; cobc 3.2 accepts 1*2, 1'A', 'AB'TO but rejects 1.5+2, so GC needs %only(GC) exceptions matching cobc measured cases. Measure the effect on golden full and NIST before committing; any golden/NIST change is a finding to report, not a test to weaken. Tests per case per dialect citing pages; Note 23 en/zh/ja.

## Time
- 2026-12-23 11:21 → 11:43 grammar-engineer (22 min)

## Log

- 2026-12-23 pm: created from T0307 Open.
- 2026-12-23 11:21 grammar-engineer: started; reading Cobol.kg delimited, T0017/T0307 tests.
- 2026-12-23 11:33 cobc 3.2 measured (-std=default mf ibm cobol85 acu, same): takes 1*2 1/2 1**2 1+C 1.5*2 1=C 1<C 1>=C 1<>C 1'A' 1"A" 1.5E3*2 1.5E3'A', 'AB'TO 'A'1 'A'+1 'A'=B B>'A'AND; refuses 1+2 1.5+2 1.5-2 1 +2 C+2 (sign+digits is a literal anywhere, not a separator matter); 78 VALUE takes any literal list (1 2), so it is no evidence. DPC: refuses 1,5E+3,5, takes 1,5E+3 and 1,5E+3.5.
- 2026-12-23 11:40 grammar: CobolPreprocessing.kg delimited excludes + * / = < > STRING; new separated (GC exception), closed/goesOnAfterQuote after str; Cobol.kg floatingPoint split period/comma forms. Tests an_operator_or_a_quote_is_no_separator, a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator. EC2 dialects 132/0. progress 40 (grammar+tests done; full runs, docs left).

- 2026-12-23 11:39 EC2 run 1: check --workspace --tests 0 warnings; parser+grammars+cobol+semantics+interp all ok (no FAILED); NIST samples 5/0; golden full cobol85 1 diff: KP009.CPY message trace now 'str < alphanumericLiteral < ...' (str ends with the lookahead closed, so its frame is the innermost at the furthest match; position 2:35, validity, counts, hash unchanged). tools/golden-parser/cobol85.corrected.tsv row 27 updated (path outside claims, golden expectation only). Note 23 en/zh/ja written. progress 75.

- 2026-12-23 11:42 EC2 run 2: cobaltite-cli all (GOLDEN=full, golden incl. updated row, NIST full) ok; kg stage core lsp ok; manual_pages 3/0. Committed 62107eb84. progress 100.

## Result

- 62107eb84 (branch t0316-separator-operators): CobolPreprocessing.kg delimited also refuses + * / = < > and an opening quote after a numeric literal; new separated = %only(GC) exception for these (cobc 3.2 takes 1*2, 1+C, 1=C, 1'A' ...); str ends with closed (word, number, + - * / = < > after a closing quote refused, GC exception; == allowed). Cobol.kg floatingPoint split: comma form (DECIMAL-POINT IS COMMA) refuses , + digits after the exponent in all dialects (cobc refuses 1,5E+3,5), takes . + digits for GC only (cobc takes 1,5E+3.5). Tests an_operator_or_a_quote_is_no_separator, a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator (HRLHLHCLANU904/905, HRLHLHCLANU014F002, HRLHLPDF603S001, HRLHLHPDF60A, cobc measurements). Note 23 en/zh/ja. compatibility.md unchanged (refusal of invalid text in strict mode, no support change).
- Golden: one expectation changed, tools/golden-parser/cobol85.corrected.tsv KP009.CPY (outside claims): message trace gains a leading "str <" since str now ends with a lookahead; position, validity, counts and hash unchanged. NIST: no change.
- Non-strict parse unchanged except 1,5E+3,5 and level numbers followed by + * / = < > or a quote (delimited, all dialects).
- Open (for todo.md, PM): (1) GC: cobc refuses COMPUTE A = 1+2 and 1 +2 (it reads +2 as a literal anywhere, an expression rule, not separators); the parser takes them. (2) opening quote right after a closing quote ('A'"B"): tokens look like continuation parts, not checked. (3) & after a closing quote: HRLHLHCLANU014F006 silent on spaces. (4) grammar does not know DECIMAL-POINT IS COMMA: 1,2 is always a decimal; comma+digits after integer/decimal literals not checked. (5) T0307 GC exception 1.5-2 rested on 78 VALUE, which in cobc takes any literal list (78 A VALUE 1 2); it stays consistent with cobc lexing -2 as a literal.

## Notes for others
- 2026-12-23 10:36 pm: from T0307 review: under DECIMAL-POINT IS COMMA, 1,5E+3,5 is not refused (CobolPreprocessing.kg:202 delimited only treats '.' ++ NUMBER as continuation). Include it.
- 2026-12-23 11:21 pm: dispatched from main 281986121.
- 2026-12-23 11:44 pm: 62107eb84 verified; golden corrected.tsv KP009 rule-stack text change accepted (position/validity/counts/hash unchanged). Review dispatched. Open items -> T0321.
- 2026-12-23 11:51 pm: review pass (afb915ee4, 11:44-11:50, 6 min): no defects. Open points relayed to T0321. -> ready-to-merge, batch 223.
- 2026-12-23 12:16 pm: merged in batch 223 (main 9bf5f0934, 2976/0).
