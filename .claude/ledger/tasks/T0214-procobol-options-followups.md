---
id: T0214
title: Pro*COBOL options follow-ups of T0202 (PLAN_RUN test, PREFETCH occurrences, COBSQL range, abbreviations)
owner: procobol-engineer
priority: 1
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0214-procobol-options-fu
branch: t0214-procobol-options-fu
depends: [T0202]
claims: [crates/cobaltite-rules/src/oracle.rs, crates/cobaltite-rules/src/cobsql.rs, crates/cobaltite-rules/tests/cases.rs]
evidence: [T0202 reviewer 2026-12-22 15:12]
commits: []
updated: 2026-12-22
---

## Brief
After T0202 merges (reviewer line 15:12 in tasks/done/T0202-*.md):
1. Test that inline PLAN_RUN=YES is refused (cases.rs has none).
2. PREFETCH=X (of()) and MEMFORPREFETCH (for_release) are still checked on every occurrence: PREFETCH=X then PREFETCH=10 is refused. Only the effective (last) occurrence counts (26 14.3.1).
3. cobsql.rs:166 calls of() without for_release, so PREFETCH=10000-65535 now passes there. Apply the release range check.
4. Option abbreviations (26 14.3): resolve instead of refusing (from T0202 Open).
Tests name pages; docs en/zh/ja if behaviour changes.

## Time

## Log

## Result

## Notes for others

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
