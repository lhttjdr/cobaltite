---
id: T0338
title: "Graph export: two programs with one PROGRAM-ID in a project get program:NAME@path ids, as graph-export.md#ids says (today they collide)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 21
progress: 90
state: running
worktree: ../koopa-rs-t0338-program-ids
branch: t0338-program-ids
depends: [T0002]
claims: [crates/cobaltite-graph, apps/cobaltite-cli/tests/graph*, docs/graph-export.md]
evidence: docs/graph-export.md#ids; T0002 Result (found by analyzing 8,920 test programs)
commits: [e8c121c89]
updated: 2026-12-23 15:18
---

## Brief

The AI indexer keys on vertex ids. graph-export.md#ids promises program:NAME@path when two programs in one project share a PROGRAM-ID; nothing writes it, so ids collide. Implement it (incremental keys and changed/removed lists must stay right), with tests; docs en/zh/ja; remove the todo item.

## Time
- 2026-12-23 14:56 → 15:17 runtime-engineer (21 min)

## Log

- 2026-12-23 pm: created from T0002 Open.
- 2026-12-23 14:56 runtime-engineer: started; read cobaltite-graph lib.rs/calls.rs, cli analyze.rs (base, upper, drill), coverage.rs.
- 2026-12-23 15:05 runtime-engineer: design: a top-level program id that another unit (file) also has becomes `NAME@unit` in its top segment, so every derived id carries it (nested `NAME@unit/INNER`); ~n inside one file stays and composes (`T~2` is only suffixed if another file has `T~2`). analyze: pass 1 without suffix, compute the duplicate set over all units, re-analyze the affected units (base and upper; a reused unit whose suffix state flips becomes `changed`); key includes the suffixed names. links: CALLS/RUNS to several programs get `ambiguous: true`. Coverage (PM note c): `run --coverage --project` computes the same set by parsing the project's files. Claims needed beyond the list: apps/cobaltite-cli/src/{analyze,coverage,run,compile,unit_test,coverage_java}.rs, crates/cobaltite-backend/src/lib.rs + examples/loop_phases.rs, docs/{zh,ja}/graph-export.md, docs/*/todo.md, docs/*/ai-loop.md (no running task claims them). Re-estimate: S 1.5 h → about 4.5 h total (coverage and the incremental pass were not in the size).

- 2026-12-23 15:10 runtime-engineer: EC2 check workspace --tests: 0 warnings. cli graph/analyze_sources/json: coverage_ids_of_a_duplicate_id failed: coverage wrote `statement:P#1` for statements before the first paragraph, the graph `statement:P//#1` (pre-existing mismatch); fixed in coverage.rs (3 places).
- 2026-12-23 15:16 runtime-engineer: commit e8c121c89. EC2: check 0 warnings; cli --test graph 38/38 (+2 ignored), analyze_sources 3/3, json 9/9, coverage 20/20, unit_test 7/7. t0002 tip still d851b2859 (no overload-signature commit yet), so nothing to merge. progress 95: all brief items done; left: merge the t0002 tip once its signature-key commit lands.

## Result

- Rule: a program in no other one whose id (with `~n`) another file of the project has too gets `@<unit>` after its name, in every id under it (`program:B@src/b.cbl`, `statement:B@src/b.cbl//#1`, `program:B@src/b2.cbl/INNER`). All duplicates get it; a unique program keeps its id. `~n` counts within a file, `@<unit>` tells files apart (`T@src/t.cbl`, `T~2`, `T@src/t2.cbl`).
- Code: cobaltite-graph `Source::shared_names`, `top_program_ids`, `shared_names`; summary `plain`; CALLS/RUNS to more than one program `ambiguous: true` (RUNS resolves by plain id). Backend `graph_shared`, `top_program_ids`. cli analyze: two passes (base, upper, drill); key includes the shared names (unchanged key without them); a reused unit whose `@<unit>` flips is re-parsed and `changed`. `--program NAME` of a shared name refused listing units; `--program NAME@<unit>` selects. Coverage: `run --coverage --project` computes the same set (parses every project program file; cost on large projects) and writes the same ids; statements before the first paragraph now `PROG//#n` as in the graph.
- Output changes beyond the duplicate case: `ambiguous: true` on CALLS where an ENTRY name is in more than one program; coverage statement ids before the first paragraph. FORMAT stays 13: 13 is not on main yet (main has 12), and nothing else changes.
- Tests (apps/cobaltite-cli/tests/graph.rs): duplicate_program_ids_get_the_unit, incremental_duplicate_program_id_added_and_removed, program_drill_of_a_duplicate_id, coverage_ids_of_a_duplicate_id.
- Docs: graph-export.md (Ids, Between programs, keys, upper layer, drill, tests) en/zh/ja; coverage.md en/zh/ja; ai-loop.md en/zh/ja; todo.md item removed.
- Open: coverage ids still differ from graph ids for a second program of one name in one file (coverage has no `~n`) and for class parts; T0002's coming overload signature keys must compose with `@<unit>` (only the top segment carries it, so they should).

## Notes for others
- 2026-12-23 14:55 pm: dispatched from t0002-analyze-test-sources d851b2859.
- 2026-12-23 15:18 pm: e8c121c89 verified; claims beyond brief accepted. Blocked until T0002 lands the signature-key commit; then merge it, recheck coverage ids (same-file ~n, class parts), and one review of T0002+T0338 together.
- 2026-12-23 15:25 pm: unblocked; merging T0002 87145747e.
