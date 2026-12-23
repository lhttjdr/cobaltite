---
id: T0307
title: "Separator rule, the rest: level-number 05E, closing quote, + * / = < > and quote after a literal, what follows an exponent"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.0
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0307-separator-rest
branch: t0307-separator-rest
depends: T0017
claims: crates/cobaltite-grammars/kg/Cobol.kg (floatingPoint), CobolPreprocessing.kg (delimited), crates/cobaltite-grammars/src/base.rs (levelNumber), crates/cobaltite-parser/tests/dialects.rs, docs/compatibility-notes.md Note 23 en/zh/ja
evidence: T0017 Result and review (tasks/T0017-fujitsu-literal-separator.md): HRLHLHCLANU904/905 list separators; `+ * / = < >` and an opening quote are not separators; cobc 3.2 GC measurements in Note 23
updated: 2026-12-23 10:39
commits: [ded82ad26, 10d79a448]
---

## Brief

Finish the separator rule of T0017 per HRLHLHCLANU904/905 (and ISO 1985 4.2.1/4.2.2, ISO 2002 8.3.1/8.3.2, IBM, Fujitsu as cited in Note 23): a word right after a level-number (`05E`), a closing quote with no separator after it, `+ * / = < >` or a quote right after a numeric literal, and text after a floating-point exponent (`1.5E+3.5`, `1.5E3_X`). Measure each case with cobc 3.2 for GC dialects. Golden full and NIST must stay unchanged; tests name the pages; Note 23 en/zh/ja.

## Time
- 2026-12-23 10:20 → 10:33 grammar-engineer (13 min)
- 2026-12-23 10:35 → 10:39 grammar-engineer (4 min)

## Log

- 2026-12-23 pm: created from T0017 Open and its review.

- 2026-12-23 10:24 grammar-engineer: cobc 3.2 measured: 05E is a word (no level), 1.5E+3.5 invalid floating literal, 1.5E3_X invalid; but 1*2, 1'A', 'AB'TO taken and 1.5+2 refused (+2 another literal). Scope this session (box ends 10:51): levelNumber (base.rs) refuses an adjacent word part; floatingPoint ++ delimited; tests in a_numeric_literal_ends_at_a_separator; Note 23 en/zh/ja. Operators/quotes need GC exceptions -> left open. Progress 50% (2 of 4 cases).
- 2026-12-23 10:33 grammar-engineer: EC2: dialects 129/129, grammars stages 10/10, COBALTITE_GOLDEN=full golden 3/3 (cobol85 510/510, pp 459/459, 0 differ), semantics+interp 56 binaries 1204/0, check grammars+parser --tests 0 warnings. NIST not run (batch). Commit ded82ad26. Remaining (operators, opening quote, closing quote) estimated 1.5 h: needs GC exceptions per the cobc table in Note 23.
- 2026-12-23 10:39 grammar-engineer: review gap fixed: literal level-numbers in Cobol.kg (831, 834, 835, 2613, 2778, 2790, 2964, 2974) get (++ delimited); tests 88E/66E/78E/01E/1E refused, 88 E taken; cobc 3.2: 05-E, 05_E, 01E, 1E, 66E, 78E, 88E all 'unexpected Identifier'; Note 23 en/zh/ja. EC2: dialects 129/129, stages 10/10, golden full 510/510 + 459/459 0 differ, semantics+interp 56 binaries 1204/0, check 0 warnings.
## Result

- ded82ad26 (branch t0307-separator-rest): levelNumber (crates/cobaltite-grammars/src/base.rs) refuses a word part right after the digits (05E, 05-E, 05_E), all dialects; floatingPoint (Cobol.kg) ends with ++ delimited, so 1.5E+3.5 is refused (1.5E3_X already was). Test a_numeric_literal_ends_at_a_separator extended (HRLHLHCLANU904/905, HRLHLHCLANU014F002). Note 23 en/zh/ja updated with a cobc 3.2 table. compatibility.md unchanged (refusal of invalid text, no support change).
- 10d79a448: literal level-numbers (01, 1, 66, 78, 88) in Cobol.kg take (++ delimited) too; 01E, 1E, 66E, 78E, 88E refused (review gap).
- Open: + * / = < > and an opening quote right after a literal, no separator after a closing quote. cobc 3.2 takes 1*2, 1'A', 'AB'TO and refuses 1.5+2, so GC needs %only(GC) exceptions and golden/NIST impact must be measured; not started: the box window (ends 10:51) left no room to measure golden and NIST for them.

## Notes for others
- 2026-12-23 10:20 pm: dispatched from main 2e8dcc4ae.
- 2026-12-23 10:34 pm: ded82ad26 verified. Task closed at the 2 cases done (level numbers, floatingPoint); estimate cut to 0.8. Rest (operators/opening quote after a literal, closing quote without separator; GC exceptions) split into T0316. Review dispatched.
- 2026-12-23 10:36 pm: review (~15 min): literal level numbers 66/78/88/01/1 (Cobol.kg :2964 :2974 :2790 :2778 :831/834) skip the check; sent back to cover them + cobc measurements of 05-E/05_E/88E. Estimate 0.8 -> 1.0.
- 2026-12-23 10:39 pm: 10d79a448 verified (review gap fixed as the reviewer proposed; accepted without re-review); ready-to-merge, batch 221.
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
