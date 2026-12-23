---
id: T0316
title: "Separator rule: literal followed by + * / = < > or a quote; closing quote without separator (GC exceptions)"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0316-separator-operators
branch: t0316-separator-operators
depends: T0307, T0310 (all edit Cobol.kg)
claims: crates/cobaltite-grammars/kg/Cobol.kg (literal delimiting), parser tests/dialects.rs, docs/compatibility-notes.md Note 23
evidence: tasks/T0307-literal-separator-rest.md (Result, Open); cobc 3.2 accepts 1*2, 1'A', 'AB'TO and rejects 1.5+2
updated: 2026-12-23
---

## Brief

The last two cases of the separator rule after T0017/T0307: a literal directly followed by + * / = < > or an opening quote, and a closing quote with no separator after it. MF/ISO manuals (HRLHLHCLANU904/905, HRLHLHCLANU014F002) require a separator; cobc 3.2 accepts 1*2, 1'A', 'AB'TO but rejects 1.5+2, so GC needs %only(GC) exceptions matching cobc measured cases. Measure the effect on golden full and NIST before committing; any golden/NIST change is a finding to report, not a test to weaken. Tests per case per dialect citing pages; Note 23 en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0307 Open.

## Result

## Notes for others
- 2026-12-23 10:36 pm: from T0307 review: under DECIMAL-POINT IS COMMA, 1,5E+3,5 is not refused (CobolPreprocessing.kg:202 delimited only treats '.' ++ NUMBER as continuation). Include it.
- 2026-12-23 11:21 pm: dispatched from main 281986121.
