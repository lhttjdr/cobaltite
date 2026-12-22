---
id: T0239
title: "MF 3.2 NCHAR extension in the grammar: JAPANESE class condition from level 10; INITIALIZE REPLACING NCHAR/JAPANESE"
owner: grammar-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0239-mf32-nchar-grammar
branch: t0239-mf32-nchar-grammar
depends: []
claims: [crates/cobaltite-grammars/kg/Cobol.kg (class condition ~9085, categoryName ~6400) and their tests]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 1, 2); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: []
updated: 2026-12-23
---

## Brief

The JAPANESE class condition is allowed only from MF level 19 (Cobol.kg:9085) but belongs to the NCHAR extension since 3.2 (HP reprint Additional Topics ch. 6, additional-topics-49.htm; Net Express 5.0 lhedbc0u). INITIALIZE ... REPLACING NCHAR/JAPANESE is missing from categoryName (~6400; HRLHLHEDBC0W). Fix both with tests naming the pages, golden full, semantics/interp if they execute; docs en/zh/ja, compatibility.

## Time

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).

## Result

## Notes for others
