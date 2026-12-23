---
id: T0321
title: "Literal separators, remaining: GC `1+2`/`1 +2` (cobc reads +2 as a literal), closing quote + opening quote, `&` after a quote, DECIMAL-POINT IS COMMA in the grammar"
owner: grammar-engineer
priority: low
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0321-separator-open
branch: t0321-separator-open
depends: T0316
claims: crates/cobaltite-grammars/kg/Cobol.kg, CobolPreprocessing.kg, parser tests/dialects.rs, Note 23
evidence: tasks/T0316-separator-operators-quotes.md (Result, Open)
updated: 2026-12-23
---

## Brief

Open cases left by T0316: (1) GC: cobc 3.2 rejects `COMPUTE A = 1+2` and `1 +2` because it reads `+2` as a literal anywhere; we accept (expression rule); (2) closing quote directly followed by an opening quote ('A'"B") is unchecked — tokens indistinguishable from continued literal parts; (3) `&` after a closing quote: HRLHLHCLANU014F006 silent on spaces — search other MF manuals/versions before deciding; (4) the grammar does not know DECIMAL-POINT IS COMMA, so `1,2` always parses as a decimal; comma+digit after integers/decimals unchecked; (5) T0307's GC exception for `1.5-2` rests on a `78 VALUE` measurement that proves nothing (cobc accepts any literal list there): re-measure in a context that discriminates. Tests per case citing pages/measurements; Note 23 en/zh/ja; golden full + NIST.

## Time

## Log

- 2026-12-23 pm: created from T0316 Open.

## Result

## Notes for others
