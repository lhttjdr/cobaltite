---
id: T0224
title: MF NOKEYCHECK - SORT USING refuses with a correct message; COMP directive tests for NOT ON SIZE ERROR alone and COMP-X
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0224-mf-nokeycheck-sort
branch: t0224-mf-nokeycheck-sort
depends: [T0216]
claims: [crates/cobaltite-interp/src/sorting.rs (sort_open), crates/cobaltite-interp/tests/mf_run_time_directives.rs]
evidence: [tasks/T0216-mf-directives-runtime-b2.md Log (delta review)]
commits: []
updated: 2026-12-22
---

## Brief

From the T0216 delta review: SORT USING of a NOKEYCHECK file whose keys differ ends the run with "failed opening … 39" (sorting.rs:126→107), which is misleading because under NOKEYCHECK the open would not give 39. Call refused_open in sort_open (sorting.rs:121) so the refusal names NOKEYCHECK, with a test. Also add the missing cases in tests/mf_run_time_directives.rs (45-87): NOT ON SIZE ERROR alone and a COMP-X target under the COMP directive, each pinned to T0211's rules.

## Time

## Log

- 2026-12-22 pm: created from the T0216 delta review.

## Result

## Notes for others
- 2026-12-22 20:58 pm: dispatched (box down).
