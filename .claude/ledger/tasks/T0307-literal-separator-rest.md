---
id: T0307
title: "Separator rule, the rest: level-number 05E, closing quote, + * / = < > and quote after a literal, what follows an exponent"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0307-separator-rest
branch: t0307-separator-rest
depends: T0017
claims: crates/cobaltite-grammars/kg/Cobol.kg (floatingPoint), CobolPreprocessing.kg (delimited), crates/cobaltite-grammars/src/base.rs (levelNumber), crates/cobaltite-parser/tests/dialects.rs, docs/compatibility-notes.md Note 23 en/zh/ja
evidence: T0017 Result and review (tasks/T0017-fujitsu-literal-separator.md): HRLHLHCLANU904/905 list separators; `+ * / = < >` and an opening quote are not separators; cobc 3.2 GC measurements in Note 23
updated: 2026-12-23
---

## Brief

Finish the separator rule of T0017 per HRLHLHCLANU904/905 (and ISO 1985 4.2.1/4.2.2, ISO 2002 8.3.1/8.3.2, IBM, Fujitsu as cited in Note 23): a word right after a level-number (`05E`), a closing quote with no separator after it, `+ * / = < >` or a quote right after a numeric literal, and text after a floating-point exponent (`1.5E+3.5`, `1.5E3_X`). Measure each case with cobc 3.2 for GC dialects. Golden full and NIST must stay unchanged; tests name the pages; Note 23 en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0017 Open and its review.

## Result

## Notes for others
