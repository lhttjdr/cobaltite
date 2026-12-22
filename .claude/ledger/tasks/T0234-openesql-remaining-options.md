---
id: T0234
title: "OpenESQL remaining options: GEN-SQLCA, BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO"
owner: procobol-engineer
priority: medium
size: L
estimate_h: 3.6
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0234-openesql-remaining
branch: t0234-openesql-remaining
depends: [T0229, T0231]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL part), crates/cobaltite-semantics (generated SQLCA)]
evidence: T0200 audit items #40 #47 #49 #51 #59; search records in docs/evidence.md (T0229)
updated: 2026-12-23
---

## Brief

Split from T0229 (its author sized the rest at 4–5 h). Implement or refuse with page IDs: GEN-SQLCA (generated SQLCA in the data division: a semantics change), BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO. Split further before dispatch if more than one area. Start after T0229 is merged.

## Time

## Log

- 2026-12-22 pm: created from T0229 Open.

## Result

## Notes for others
