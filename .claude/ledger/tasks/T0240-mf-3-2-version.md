---
id: T0240
title: "MF:3.2 as a version: the 3.2 (MPE5.0) word table plus TYPEDEF, and 3.2 defaults (MF(10), lock mode 2)"
owner: grammar-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0240-mf-3-2-version
branch: t0240-mf-3-2-version
depends: [T0238]
claims: [crates/cobaltite-grammars/src/dialects.rs (MF versions, word tables), crates/cobaltite-rules MF version defaults, docs/dialect-versions.md (3.2 rows)]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 3); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: []
updated: 2026-12-23
---

## Brief

Level 10 now takes the Object COBOL 4.1 table, which differs from 3.2's (MPE5.0 table in the HP reprint). Add MF:3.2 as a version with the MPE5.0 table plus TYPEDEF (changes.1), decide COMP-6, MODIFIED and INVOKED from the pages, and the 3.2 defaults (MF(10), lock mode 2) with page IDs. Branched from t0238-mf-3-2j-research (its docs). Tests; docs en/zh/ja; compatibility version table.

## Time

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).

## Result

## Notes for others
