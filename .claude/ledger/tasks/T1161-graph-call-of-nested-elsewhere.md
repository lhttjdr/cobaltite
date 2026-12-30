---
id: T1161
title: Graph: a CALL is joined to a program contained in another file, which only its container can call
short: 图：CALL 错连到别的文件里的嵌套程序
state: ready-to-merge
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1161-graph-calls
branch: t1161-graph-calls
depends: []
claims: []
progress: 100
commits: [631e5d88d, b223f7e06, cd17d4e8e, 2962e7e7b]
actual_min: 48
updated: 2026-12-30 09:02
batch: 299
---

## Brief

crates/cobaltite-graph/src/calls.rs:443, is_there :580. HRLHLHCLANU008: only its container (COMMON: also programs in it) can name it. CALL "inn", INN inside OUTER of another file: run says there is no program, the graph joins it to OUTER/INN. Found by the code review of T1017, whose summary needs the same scope: use one function.

## Log
- 2026-12-30 07:43 study, points and T0997 read: the branch of T0997 has no change in cobaltite-graph. Cases added before coding: GRF-105 to 108 and more in 099, 102, 104.
- 2026-12-30 08:00 one function `Scopes::reached`; 13 conditions dropped alone, each red (selfcheck/T1161-logs/conditions.log); is_own and is_there had no test before, now GRF-105.
- 2026-12-30 08:08 committed 631e5d88d; suites and precheck green (selfcheck/T1161-logs/suites.log, precheck.log). progress: rows with a green test.
- 2026-12-30 08:11 design review, 3 points: b223f7e06. A program before an ENTRY for Micro Focus only, as run refuses ENTRY of the other dialects.
- 2026-12-30 08:33 source of the order corrected to ours, as run: cd17d4e8e; graph_cases, docs_contents, manual_pages green (selfcheck/T1161-logs/citation.log).
- 2026-12-30 09:00 meeting with T0997: 2962e7e7b in t1161-join (GRF-111); red first, then green (selfcheck/T1161-logs/join.log).

## Time
- 2026-12-30 07:43 → 08:09 (26 min) runtime-engineer
- 2026-12-30 08:11 → 08:23 (12 min) runtime-engineer
- 2026-12-30 08:52 → 09:02 (10 min) runtime-engineer

## Result
CALLS, PASSES, ambiguous, not-found and linkage-memory of the graph go by the scope of names, asked in `Scopes::reached` (crates/cobaltite-graph/src/calls.rs). Rows GRF-095 to 110. Self-check: selfcheck/T1161-design.tsv, T1161-code.tsv.

## Notes for others
- Another rule: the index (find callers and callees, calls.csv, external.csv, desktop) knows no contained programs (studies/T1161.md, 6).
- Another rule: `--base` loses the RUNS edge of a transaction when the program it names is removed (delete.jsonl takes the vertex with its unit, upsert.jsonl has program:INN with found false, not the edge).
- `Linker::find` of semantics (check, lint) takes a separate program and an ENTRY of one name in two files as not known, where run takes the program.
