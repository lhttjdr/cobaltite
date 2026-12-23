---
id: T0310
title: "GOBACK GIVING/RETURNING: arithmeticExpression too wide (cobc 3.2 refuses 1 + 2); per-dialect rule"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0310-goback-width
branch: t0310-goback-width
depends: T0017, T0307 (both edit Cobol.kg)
claims: crates/cobaltite-grammars/kg/Cobol.kg (gobackStatement ~6194), parser tests/dialects.rs, docs if a note is needed
evidence: T0017 Log 10:01 (tasks/T0017-fujitsu-literal-separator.md): gobackStatement = (addressOf | identifier | integer) %not moreArithmeticOp | %except(MF) arithmeticExpression; cobc 3.2 accepts GOBACK RETURNING 1.5 but refuses 1 + 2
updated: 2026-12-23
---

## Brief

Find what each dialect allows after GOBACK GIVING/RETURNING (IBM LRM, ISO 2002, GC by cobc 3.2, Fujitsu, MF already integer/identifier) and narrow `arithmeticExpression` to what the manuals and cobc allow. Tests per dialect naming the pages; golden full and NIST unchanged.

## Time

## Log

- 2026-12-23 pm: created from T0017 (batch 218 red analysis).

## Result

## Notes for others
