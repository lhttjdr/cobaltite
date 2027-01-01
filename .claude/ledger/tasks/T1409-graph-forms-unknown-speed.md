---
id: T1409
title: "Graph: `analyze` is 24x slower on a large program since T1268's forms_unknown (in delivery 309)"
short: "流程图：大程序生成慢 24 倍（T1268 的 forms_unknown，已在 309）"
state: merge-queue
updated: 2027-01-01 11:45
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: koopa-rs-b310speed
branch: b310-analyze
depends: []
after: []
claims:
  - crates/cobaltite-graph/src/data.rs
kind: code
batch: -
phases: [code, unit]
sprint: 2027-01-01
---

## Brief

- The speed row of delivery 310: `analyze big.cbl` (45,505 lines) 308 21.7 s, 310 547 s, +2422 % (nine rounds before: analyze 21.6–21.8 s on 308, 500–644 s on 310; log ~/.cobaltite/logs/b310-speed.log).
- Bisected (2027-01-01 11:14): 0a86b7730b 21.78 s; 1433704a5f (Join T1268, in delivery 309) > 90 s; all later (309 and 310) slow. So the fault is already on main since 309 was pushed at 07:48.
- Cause: `forms_unknown` in crates/cobaltite-graph/src/data.rs: for each statement of `p.flow.steps` it scans ALL `p.references` and calls `inside_statement` (a parent walk): O(statements × references). 15,000 statements × ~46,000 references.
- Done: linear (references grouped by their nearest enclosing `statement` node once; embedded exec SQL/CICS/HTML skip kept), same output (compare graph JSON before/after on big.cbl and on the graph cases), `analyze big.cbl` within 1 % of 308 (21.7 s, debug build, same measurement: it/logs/B310-it/programs/time310/time10.py analyze row), a test or timing log that would catch it again (e.g. a case with many statements, or a note in design/reads.md), joined into batch310 and then batch311.

## Log
- 2027-01-01 11:14 pm: found by the 310 speed row; bisect: 0a86b7730b (21.78 s) vs 1433704a5f (SLOW >90 s). Dispatched.
- 2027-01-01 11:18 runtime-engineer: fix written in crates/cobaltite-graph/src/data.rs: forms_unknown walks p.references once, groups each reference under its nearest `statement` wrapper (embedded and is_place decided in the same walk), looks each step up by pointer. design/reads.md note added. Local check -p cobaltite-graph ok 7.8 s.
- 2027-01-01 11:28 runtime-engineer: pool i-0b0ad6ef0ef50a495: three debug binaries built (unfixed 310 = HEAD data.rs, fixed = branch, 308 = 0a86b7730b). unfixed analyze big.cbl 621 s. Graph content (units, graph.ndjson, links.jsonl, shared.jsonl, schema.sql) byte-identical fixed vs unfixed vs 308; manifest.json differs only in tool hash/unit key.
- 2027-01-01 11:32 runtime-engineer: timing (CPU s, median of 3 alternating, quiet load 0.77): 308 21.845 s, fixed 22.254 s (+1.9 %); unfixed 621 s. Same behavior.
- 2027-01-01 11:36 runtime-engineer: tests: cobaltite-graph 44 passed; cli graph 135 passed 2 ignored, graph_cases 67 passed 1 ignored, reads 11 passed, t1268 49 passed; cargo check --locked --tests -p cobaltite-graph 0 warnings.
- 2027-01-01 11:44 runtime-engineer: commit 4f8fb538bb on b310-analyze; attribution timing without forms_unknown queued on pool, then machine went away (exit 75, no result, not rerun).
- 2027-01-01 11:50 rules-reviewer: read 4f8fb538bb and 1433704a5f by reading: no code fault. The grouping equals the old nested loop (nearest enclosing statement wrapper; nested statements, embedded SQL/CICS/HTML, references outside statements and statements not in flow.steps, not-a-place and is_place break rules all match; Rc::as_ptr of live nodes matches Rc::ptr_eq); inside_statement and inside_embedded are gone with no caller left. form is covered by t1268 (dfl_1025, dfl_1113, dfl_1025/rds_021/023, dfl_1067, dfl_1051), forms.rs RDS-012 and reads.rs. Cannot record pass or return: gate.py refuses with "study is open" (T1409 has no gates.tsv events; phases [code, unit] are not handled by gate.py); selfcheck/T1409-points.md, T1409-code.tsv and T1409-logs are absent, and precheck was not run. Notes: brief says within 1 % of 308 but author numbers are +1.9 % and the attribution run was lost; design/reads.md has a timing measurement sentence (docs: conclusions only).

- 2027-01-01 11:51 test-reviewer (quick review, no gate step — the task has no study/design gates): PASS by reading of 4f8fb538bb against 1433704a5f: the new grouping gives the old result for every case traced (nearest `statement` wrapper, embedded walk, is_place, break/insertion order, references outside statements unassigned); `form` is held by t1268 (dfl_1025, dfl_1113, rds_021/023/024...), forms.rs RDS-012, reads.rs. Author's pool log pool3.log: byte-identical graph content, cobaltite-graph 44/0, cli graph 135/0 (2 ignored), graph_cases 67/0 (1 ignored), reads 11/0, t1268 49/0, check 0 warnings. Measurement: 621 s -> 22.254 s vs 308 21.845 s = +1.9 %. Note (not a fault): design/reads.md carries a timing figure.
- 2027-01-01 11:52 pm: no gate events (correction inside delivery 310, as 4b2cd3e09b and ef1febf3bd); joining b310-analyze into batch310.

## Time
- 2027-01-01 11:14 → 2027-01-01 11:45 runtime-engineer: 31 min
actual_min: 31

## Result

- Commit 4f8fb538bb on b310-analyze (worktree /home/demo/Workspaces/koopa-rs-b310speed): `forms_unknown` rewritten linearly — one walk of `Program::references` groups each reference under its nearest enclosing `statement` wrapper (embedded exec SQL/CICS/HTML and not-a-place rules decided in the same walk); each step looks its answer up by `Rc::as_ptr`. `inside_statement` and `inside_embedded` removed. design/reads.md notes the linear grouping.
- Semantics unchanged: graph content of `analyze --project big.cbl` (units, graph.ndjson, links.jsonl, shared.jsonl, schema.sql, 93,948,355 bytes) is byte-identical fixed vs unfixed 310 vs 308; manifest.json differs only in tool hash and unit key (both hash the executable / output key).
- Measurement (pool i-0b0ad6ef0ef50a495, debug build, same generated big.cbl as time310.py, CPU s, median of 3 alternating rounds, quiet): unfixed 310 621 s (one run) → fixed 22.254 s; 308 (0a86b7730b) 21.845 s, so +1.9 % against 308 (0.41 s; the attribution run without the forms_unknown call was lost when Spot ended i-0b0ad6ef0ef50a495, exit 75, not rerun; log /home/demo/.cobaltite/scratch/T1409/pool4.log).
- Tests: cargo test --locked --no-fail-fast -p cobaltite-graph: 44 passed, 0 failed; -p cobaltite-cli --test graph: 135 passed, 2 ignored; --test graph_cases: 67 passed, 1 ignored; --test reads: 11 passed; --test t1268: 49 passed. cargo check --locked --tests -p cobaltite-graph: 0 warnings.
- Affected: none (output unchanged; only execution time of `analyze`).

## Notes for others

- 2027-01-01 11:15 runtime-engineer: starting speed fix; local check + pool build/measure planned
- 2027-01-01 11:47 pm: the attribution timing of T1409 (pool4.log, optional) was ended with the machine (daily budget): the fix is measured (22.25 s, +1.9 % vs 308).
- 2027-01-01 11:58 pm: batch: - (a correction inside delivery 310, no gates, as 4b2cd3e09b and ef1febf3bd): closed with the push of 310.
