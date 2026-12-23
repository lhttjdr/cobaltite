---
id: T0321
title: "Literal separators, remaining: GC `1+2`/`1 +2` (cobc reads +2 as a literal), closing quote + opening quote, `&` after a quote, DECIMAL-POINT IS COMMA in the grammar"
owner: grammar-engineer
priority: low
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0321-literal-separators-rest
branch: t0321-literal-separators-rest
depends: T0316
claims: crates/cobaltite-grammars/kg/Cobol.kg, CobolPreprocessing.kg, parser tests/dialects.rs, Note 23
evidence: tasks/T0316-separator-operators-quotes.md (Result, Open)
updated: 2026-12-23
---

## Brief

Open cases left by T0316: (1) GC: cobc 3.2 rejects `COMPUTE A = 1+2` and `1 +2` because it reads `+2` as a literal anywhere; we accept (expression rule); (2) closing quote directly followed by an opening quote ('A'"B") is unchecked — tokens indistinguishable from continued literal parts; (3) `&` after a closing quote: HRLHLHCLANU014F006 silent on spaces — search other MF manuals/versions before deciding; (4) the grammar does not know DECIMAL-POINT IS COMMA, so `1,2` always parses as a decimal; comma+digit after integers/decimals unchecked; (5) T0307's GC exception for `1.5-2` rests on a `78 VALUE` measurement that proves nothing (cobc accepts any literal list there): re-measure in a context that discriminates. Tests per case citing pages/measurements; Note 23 en/zh/ja; golden full + NIST.

## Time
- 2026-12-23 14:21 → (open) grammar-engineer

## Log

- 2026-12-23 pm: created from T0316 Open.
- 2026-12-23 14:21 grammar-engineer: started in worktree on b87975b2e; reading T0316 Result and CobolPreprocessing.kg.

## Result

## Notes for others
- 2026-12-23 11:51 pm: relayed from T0316 review (tasks/T0316-*.md): (1) goesOnAfterQuote in CobolPreprocessing.kg:335: no test per value for - * / > right after a closing quote (`'A'-1`, `'A'*2`, `'A'>B`), and the (= %not =) exception looks unreachable: test or remove; (2) prefixed literals X'41'TO, N'A'TO lack own cases; (3) strict mode now also reports for ACU, RM, Fujitsu, Hitachi on MF + ISO 1989:1985 4.2.1 evidence only: find each vendor page or limit the report.
- 2026-12-23 14:20 pm: dispatched from t0034-mf-window1-checks b87975b2e (ready-to-merge, batch 228).
