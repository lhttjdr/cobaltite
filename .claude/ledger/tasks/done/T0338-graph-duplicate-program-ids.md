---
id: T0338
title: "Graph export: two programs with one PROGRAM-ID in a project get program:NAME@path ids, as graph-export.md#ids says (today they collide)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 37
progress: 100
state: merged
worktree: ../koopa-rs-t0338-program-ids
branch: t0338-program-ids
depends: [T0002]
claims: [crates/cobaltite-graph, apps/cobaltite-cli/tests/graph*, docs/graph-export.md]
evidence: docs/graph-export.md#ids; T0002 Result (found by analyzing 8,920 test programs)
commits: [e8c121c89, 854aa3d87, ed800c5c4]
updated: 2026-12-23 15:46
---

## Brief

The AI indexer keys on vertex ids. graph-export.md#ids promises program:NAME@path when two programs in one project share a PROGRAM-ID; nothing writes it, so ids collide. Implement it (incremental keys and changed/removed lists must stay right), with tests; docs en/zh/ja; remove the todo item.

## Time
- 2026-12-23 14:56 → 15:17 runtime-engineer (21 min)
- 2026-12-23 15:25 → 15:37 runtime-engineer (12 min)
- 2026-12-23 15:42 → 15:46 runtime-engineer (4 min)

## Log

- 2026-12-23 pm: created from T0002 Open.
- 2026-12-23 14:56 runtime-engineer: started; read cobaltite-graph lib.rs/calls.rs, cli analyze.rs (base, upper, drill), coverage.rs.
- 2026-12-23 15:05 runtime-engineer: design: a top-level program id that another unit (file) also has becomes `NAME@unit` in its top segment, so every derived id carries it (nested `NAME@unit/INNER`); ~n inside one file stays and composes (`T~2` is only suffixed if another file has `T~2`). analyze: pass 1 without suffix, compute the duplicate set over all units, re-analyze the affected units (base and upper; a reused unit whose suffix state flips becomes `changed`); key includes the suffixed names. links: CALLS/RUNS to several programs get `ambiguous: true`. Coverage (PM note c): `run --coverage --project` computes the same set by parsing the project's files. Claims needed beyond the list: apps/cobaltite-cli/src/{analyze,coverage,run,compile,unit_test,coverage_java}.rs, crates/cobaltite-backend/src/lib.rs + examples/loop_phases.rs, docs/{zh,ja}/graph-export.md, docs/*/todo.md, docs/*/ai-loop.md (no running task claims them). Re-estimate: S 1.5 h → about 4.5 h total (coverage and the incremental pass were not in the size).

- 2026-12-23 15:10 runtime-engineer: EC2 check workspace --tests: 0 warnings. cli graph/analyze_sources/json: coverage_ids_of_a_duplicate_id failed: coverage wrote `statement:P#1` for statements before the first paragraph, the graph `statement:P//#1` (pre-existing mismatch); fixed in coverage.rs (3 places).
- 2026-12-23 15:16 runtime-engineer: commit e8c121c89. EC2: check 0 warnings; cli --test graph 38/38 (+2 ignored), analyze_sources 3/3, json 9/9, coverage 20/20, unit_test 7/7. t0002 tip still d851b2859 (no overload-signature commit yet), so nothing to merge. progress 95: all brief items done; left: merge the t0002 tip once its signature-key commit lands.
- 2026-12-23 15:25 runtime-engineer: PM: merge t0002 87145747e (signature ids, coverage ids from program_ids). Merged without commit; conflicts: graph lib.rs (now `program_ids_in(model, unit, shared)` on top of `program_ids`; `top_program_ids` from `program_ids`), cli coverage/run/compile/unit_test/coverage_java (took theirs; `SharedIds::of_file` applied in `lowered_with` through `program_ids_in`), docs: the @unit paragraph moved under "Names of programs" en/zh/ja, links to it, coverage.md and ai-loop.md en/zh/ja. Coverage test now checks every coverage id (program, nested, paragraphs, statements) is a graph vertex, alone and with @unit. EC2 check: 0 warnings.
- 2026-12-23 15:37 runtime-engineer: merge commit 854aa3d87 (parents e8c121c89, 87145747e). EC2: check 0 warnings; cli graph 38/38 (+2 ignored), analyze_sources 7/7, coverage 20/20, json 9/9, unit_test 7/7; cobaltite-graph --lib 22/22; tools/analyze-test-sources.sh: 8,920 programs, 170 groups, failed 0, errors 0, stderr 0, duplicate ids 0, empty names 0. progress 100.

- 2026-12-23 15:41 rules-reviewer: joint review T0002+T0338 at 854aa3d87: merge keeps the union of fn names (analyze_sources/graph lib/coverage/parser removals are T0002's own renames); docs en/zh/ja, todo, FORMAT 13 ok; tests cite LR 6.4 p.111/112, lrooxt 17.4, HRLHLHOOXT01, GUID-DE841EF9. Findings: (1) coverage SharedIds::of_file compares a non-canonical CLI path with the canonical project root (run.rs:505, coverage.rs:354): symlinked root, '..' (Unix absolute keeps it) or other case on Windows -> unit not found -> plain ids, silently; (2) --program drill decides @unit of the other top programs of the unit among the parsed files only (analyze.rs:221-222, documented) so drill ids can differ from the full graph; (3) '@' not escaped in names (ids.rs escaped), NAME@unit not uniquely decodable (doubt); (4) ENTRY-name ambiguous: true and same-file ~n coverage have no test. Verdict: mergeable after (1), or (1) logged as open.
- 2026-12-23 15:46 runtime-engineer: review fixes, commit ed800c5c4: (1) coverage finds the unit by canonical path among the project's program files (`..`, symlink, case); (2) drill decides @unit over all program files (parsed for names only), so drill ids = full ids; docs say so (proj100 table predates); (3) `@` escaped as %40 in names, documented en/zh/ja; (4) tests: coverage via `..` and symlink (unix), program_drill_ids_are_those_of_the_full_graph, at_in_a_name_is_escaped, call_of_an_entry_of_two_programs_is_ambiguous, coverage_ids_with_a_repeated_name_in_one_file. EC2: check 0 warnings; cli graph 42/42 (+2 ignored), coverage 20/20, analyze_sources 7/7, json 9/9, unit_test 7/7; graph --lib 22/22.

## Result

- Rule: a program in no other one whose id (with `~n`) another file of the project has too gets `@<unit>` after its name, in every id under it (`program:B@src/b.cbl`, `statement:B@src/b.cbl//#1`, `program:B@src/b2.cbl/INNER`). All duplicates get it; a unique program keeps its id. `~n` counts within a file, `@<unit>` tells files apart (`T@src/t.cbl`, `T~2`, `T@src/t2.cbl`).
- Code: cobaltite-graph `Source::shared_names`, `top_program_ids`, `shared_names`; summary `plain`; CALLS/RUNS to more than one program `ambiguous: true` (RUNS resolves by plain id). Backend `graph_shared`, `top_program_ids`. cli analyze: two passes (base, upper, drill); key includes the shared names (unchanged key without them); a reused unit whose `@<unit>` flips is re-parsed and `changed`. `--program NAME` of a shared name refused listing units; `--program NAME@<unit>` selects. Coverage: `run --coverage --project` computes the same set (parses every project program file; cost on large projects) and writes the same ids; statements before the first paragraph now `PROG//#n` as in the graph.
- Output changes beyond the duplicate case: `ambiguous: true` on CALLS where an ENTRY name is in more than one program; coverage statement ids before the first paragraph. FORMAT stays 13: 13 is not on main yet (main has 12), and nothing else changes.
- Tests (apps/cobaltite-cli/tests/graph.rs): duplicate_program_ids_get_the_unit, incremental_duplicate_program_id_added_and_removed, program_drill_of_a_duplicate_id, coverage_ids_of_a_duplicate_id.
- Docs: graph-export.md (Ids, Between programs, keys, upper layer, drill, tests) en/zh/ja; coverage.md en/zh/ja; ai-loop.md en/zh/ja; todo.md item removed.
- After merging T0002 (854aa3d87): `cobaltite_graph::program_ids_in(model, unit, shared)` adds `@<unit>` after the top-level name given by `program_ids`, so it composes with signatures and `~n` (`program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`). Coverage takes its ids from it (`SharedIds::of_file` in `lowered_with`). That closes both earlier coverage gaps: T0002's `coverage_ids_are_graph_ids` covers class parts and signatures, and `coverage_ids_of_a_duplicate_id` checks that every coverage id is a graph vertex with and without `@<unit>`. The @unit rules sit under "Names of programs" in graph-export.md en/zh/ja.
- Review fixes (ed800c5c4): coverage units by canonical path; drill ids equal full-graph ids (all program files parsed for names); `@` escaped `%40`; tests for ENTRY `ambiguous` and coverage `~n` added.
- Open: the drill timing table in graph-export.md predates the name scan and was not measured again.

## Notes for others
- 2026-12-23 14:55 pm: dispatched from t0002-analyze-test-sources d851b2859.
- 2026-12-23 15:18 pm: e8c121c89 verified; claims beyond brief accepted. Blocked until T0002 lands the signature-key commit; then merge it, recheck coverage ids (same-file ~n, class parts), and one review of T0002+T0338 together.
- 2026-12-23 15:25 pm: unblocked; merging T0002 87145747e.
- 2026-12-23 15:37 pm: 854aa3d87 verified (merge of T0002 87145747e; clean, trailers); joint review T0002+T0338 dispatched.
- 2026-12-23 15:41 pm: joint review findings 1-3 to be fixed now (path canonicalization, drill ids equal full ids, escape @), plus 2 tests; sent to T0338 author.
- 2026-12-23 15:47 pm: ed800c5c4 verified (4 findings fixed, tests added); ready-to-merge together (batch 231). Drill timing follow-up -> T0348.
- 2026-12-23 15:48 pm: in batch 231.
- 2026-12-23 16:01 pm: merged in batch 231 (main 445a59191, pushed).
