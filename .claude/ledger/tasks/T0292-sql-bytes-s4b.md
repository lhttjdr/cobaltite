---
id: T0292
title: "T0271 S4b: JDBC byte access measured (getCHAR/setCHAR), implement or refuse"
owner: java-engineer
priority: high (Japanese)
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0292-sql-bytes-s4b
branch: t0292-sql-bytes-s4b
depends: [T0291, T0253]
claims: [see T0271 Result step S4b]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step S4b of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S4b. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 09:58 → (open) java-engineer

## Log

- 2026-12-23 pm: created from the T0271 design.

## Result

## Notes for others
- 2026-12-23 09:57 pm: scope added from T0291 review (tasks/T0291-sql-bytes-s4a.md Log): S4a items deferred here: byte[] values, Chars puts, Database interface in bytes (Java); Java DB log bytes 81E0 vs 8790.
- 2026-12-23 09:57 pm: dispatched from t0291-sql-bytes-s4a df14602e6 (review passed).
