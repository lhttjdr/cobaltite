---
id: T0338
title: "Graph export: two programs with one PROGRAM-ID in a project get program:NAME@path ids, as graph-export.md#ids says (today they collide)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 10
state: running
worktree: ../koopa-rs-t0338-program-ids
branch: t0338-program-ids
depends: [T0002]
claims: [crates/cobaltite-graph, apps/cobaltite-cli/tests/graph*, docs/graph-export.md]
evidence: docs/graph-export.md#ids; T0002 Result (found by analyzing 8,920 test programs)
updated: 2026-12-23 15:20
---

## Brief

The AI indexer keys on vertex ids. graph-export.md#ids promises program:NAME@path when two programs in one project share a PROGRAM-ID; nothing writes it, so ids collide. Implement it (incremental keys and changed/removed lists must stay right), with tests; docs en/zh/ja; remove the todo item.

## Time
- 2026-12-23 14:56 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0002 Open.
- 2026-12-23 14:56 runtime-engineer: started; read cobaltite-graph lib.rs/calls.rs, cli analyze.rs (base, upper, drill), coverage.rs.
- 2026-12-23 15:20 runtime-engineer: design: a top-level program id that another unit (file) also has becomes `NAME@unit` in its top segment, so every derived id carries it (nested `NAME@unit/INNER`); ~n inside one file stays and composes (`T~2` is only suffixed if another file has `T~2`). analyze: pass 1 without suffix, compute the duplicate set over all units, re-analyze the affected units (base and upper; a reused unit whose suffix state flips becomes `changed`); key includes the suffixed names. links: CALLS/RUNS to several programs get `ambiguous: true`. Coverage (PM note c): `run --coverage --project` computes the same set by parsing the project's files. Claims needed beyond the list: apps/cobaltite-cli/src/{analyze,coverage,run,compile,unit_test,coverage_java}.rs, crates/cobaltite-backend/src/lib.rs + examples/loop_phases.rs, docs/{zh,ja}/graph-export.md, docs/*/todo.md, docs/*/ai-loop.md (no running task claims them). Re-estimate: S 1.5 h → about 4.5 h total (coverage and the incremental pass were not in the size).

## Result

## Notes for others
- 2026-12-23 14:55 pm: dispatched from t0002-analyze-test-sources d851b2859.
