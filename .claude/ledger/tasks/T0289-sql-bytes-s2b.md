---
id: T0289
title: "T0271 S2b: receive side in bytes, escapes removed, docs"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0289-sql-bytes-s2b
branch: t0289-sql-bytes-s2b
depends: [T0288]
claims: [see T0271 Result step S2b]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step S2b of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S2b. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 07:50 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 07:51 procobol-engineer: started; read T0271 S2b scope, T0287/T0288 Results.
- 2026-12-23 08:15 procobol-engineer: code done (nls escapes deleted, Value::Chars cells/puts, messages as bytes, describe names as bytes, PM items 1-3); cargo check workspace --tests 0 warnings. Progress 60% (code + check; tests, oracle, docs left).

## Result

## Notes for others
- 2026-12-23 07:49 pm: dispatched; worktree from t0288-sql-bytes-s2a 92e953f82 (S2b and S3 in parallel, per T0271 order).
- 2026-12-23 07:55 pm: added from the T0288 review: DB LOB WRITE AL32UTF8 test, U+FFFD check only where set.escapes(), ROWID strict.
