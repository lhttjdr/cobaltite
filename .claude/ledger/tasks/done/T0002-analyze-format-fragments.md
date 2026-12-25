---
id: T0002
title: "analyze: try the programs that tests build with format!"
owner: runtime-engineer
state: merged
priority: low
size: M
estimate_h: 1.5
actual_min: 63
progress: 100
started: 2026-12-23 14:16
finished: 2026-12-23 15:25
worktree: ../koopa-rs-t0002-analyze-test-sources
branch: t0002-analyze-test-sources
depends: []
claims: [apps/cobaltite-cli/tests/analyze_sources.rs (new), tools/, docs/todo.md, docs/ai-loop.md, docs/graph-export.md (+zh, ja), crates/cobaltite-parser/src/parser.rs (dump hook; unclaimed)]
  - crates/cobaltite-graph/**
evidence: []
commits: [56869ddde, d851b2859, 87145747e]
updated: 2026-12-23 15:25
---

## Brief

todo.md "Analyze on the test sources and on 1,000 programs": the texts that crates/cobaltite-interp/tests and crates/cobaltite-java/tests build with format! from fragments were not analyzed. Assemble them into complete programs (e.g. dump them from the tests) and run `cobaltite analyze` on them; fix any crash or error found, with a test.

## Time
- 2026-12-23 14:16 → 14:51 runtime-engineer (35 min)
- 2026-12-23 14:52 → 14:55 runtime-engineer (3 min)
- 2026-12-23 15:00 → 15:25 runtime-engineer (25 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 14:16 runtime-engineer: started in worktree koopa-rs-t0002-analyze-test-sources
- 2026-12-23 14:20 runtime-engineer: dump hook COBALTITE_DUMP_SOURCES in CobolParser::parse (cobaltite-parser/src/parser.rs, claimed by nobody: added to claims); tools/analyze-test-sources.sh written; first EC2 run
- 2026-12-23 14:33 runtime-engineer: run 1: 8752 programs dumped from 44 test binaries; 108 of 213 groups analyzed (script bugs: dialect dir names, xargs quotes, fixed), all exit 0, no manifest errors. Found: class parts (FACTORY/OBJECT/CLASS-OBJECT) and methods named by literals all got one id (program:ACCOUNT/, ACCOUNT//), fixed in cobaltite-graph own_name + tests/analyze_sources.rs; docs graph-export id row (claims +docs/graph-export.md, unclaimed). Also: documented @path suffix for duplicate PROGRAM-IDs is not implemented (open). progress 45 (steps 1,2 done; 3 partly)

- 2026-12-23 14:51 runtime-engineer: run 2-4: 8,920 programs, 170 projects, 26,424 units: 0 failed, 0 errors, 0 stderr. Duplicate vertex ids per unit (new check in the script): 2,222 before, 30 after the class-part fix (overloaded methods), 0 after NAME~n. Tests: cobaltite-parser --lib texts_are_dumped 1/1; cobaltite-cli --test analyze_sources 3/3, --test graph 34/34 (2 ignored). cargo check --workspace --tests: 0 warnings. Commit 56869ddde. progress 100 (all four steps of the brief)

- 2026-12-23 14:55 runtime-engineer: PM decision: graph FORMAT 12 -> 13 (d851b2859); graph.rs pins 13 and refuses 12; docs graph-export title/status + ai-loop en/zh/ja; json.md names no graph format. cli --test graph 34/34 (2 ignored), analyze_sources 3/3, json 20/20; check workspace 0 warnings. Claims on parser.rs and graph-export.md confirmed by PM; @path collision is a separate task.

- 2026-12-23 15:14 runtime-engineer: review fixes in progress: ids.rs in cobaltite-graph (method name + USING signature, RETURNING left out per Enterprise COBOL 6.4 LR p.111-112; literal case kept per LR p.111 and HRLHLHOOXT01; FACTORY/OBJECT/CLASS-OBJECT/INDEXER/iterator names, kind fallback; escaping; ~n only for same name in one file; panic instead of silent fallback); coverage ids from cobaltite_graph::program_ids via Lowered.ids, and statements before the first paragraph now PROG//#n as in the graph (was PROG#n); script FAILED for groups + STDERR always + EMPTY-NAME; parser .part with pid + test for no dump from files; docs graph-export Names of programs, coverage.md, ai-loop (en/zh/ja). First run: 5/7 analyze_sources, 2 fixed (iterator name, coverage PROG//).

- 2026-12-23 15:25 runtime-engineer: review fixes committed 87145747e. Tests: graph --lib 22/22; parser --lib texts_are_dumped 2/2; rules manual_pages 3/3; cli analyze_sources 7/7, graph 34/34 (2 ignored), coverage 9/9, json 20/20, unit_test 7/7; script: 170 groups, 0 failed/errors/stderr/duplicates/empty names; check workspace 0 warnings. Deviation: RETURNING left out of the signature (LR 6.4 p.112: return type not part of it). Also found and fixed: coverage statements before the first paragraph were PROG#n (graph PROG//#n); coverage report cut function names at the last :.

- 2026-12-23 15:41 rules-reviewer: joint review T0002+T0338 at 854aa3d87: merge keeps the union of fn names (analyze_sources/graph lib/coverage/parser removals are T0002's own renames); docs en/zh/ja, todo, FORMAT 13 ok; tests cite LR 6.4 p.111/112, lrooxt 17.4, HRLHLHOOXT01, GUID-DE841EF9. Findings: (1) coverage SharedIds::of_file compares a non-canonical CLI path with the canonical project root (run.rs:505, coverage.rs:354): symlinked root, '..' (Unix absolute keeps it) or other case on Windows -> unit not found -> plain ids, silently; (2) --program drill decides @unit of the other top programs of the unit among the parsed files only (analyze.rs:221-222, documented) so drill ids can differ from the full graph; (3) '@' not escaped in names (ids.rs escaped), NAME@unit not uniquely decodable (doubt); (4) ENTRY-name ambiguous: true and same-file ~n coverage have no test. Verdict: mergeable after (1), or (1) logged as open.

## Result
Review round (87145747e): method ids by USING signature (no RETURNING, LR 6.4 pp.111-112), literal case kept, escaping, INDEXER/iterator names, ~n only within a file; coverage ids = graph ids (Lowered.ids), PROG//#n, report split_once; script FAILED for groups/STDERR always/EMPTY-NAME; parser no dump from files + pid in .part; docs graph-export Names of programs, coverage.md, ai-loop en/zh/ja. Tests as in the log line above.
Commit 56869ddde in t0002-analyze-test-sources.
- Dump: COBALTITE_DUMP_SOURCES in CobolParser::parse (crates/cobaltite-parser/src/parser.rs), unit test texts_are_dumped_by_format_and_dialect.
- Script: tools/analyze-test-sources.sh (tests of cobaltite-interp + cobaltite-java with the dump, projects by test/format/dialect, analyze with the debug build, per-program rerun of failed groups, report FAILED/ERROR/STDERR/DUPLICATE).
- Result: no crash, no error, no stderr on 8,920 programs. Defect found and fixed in crates/cobaltite-graph/src/lib.rs: FACTORY/OBJECT/CLASS-OBJECT and methods named by literals had empty names (one id for all), overloaded methods one vertex; now CLASS/OBJECT/NAME and NAME~n. Tests apps/cobaltite-cli/tests/analyze_sources.rs (3).
- Tests: parser lib 1/1, cli analyze_sources 3/3, cli graph 34/34; check workspace 0 warnings.
- Docs: ai-loop.md new section (en/zh/ja), graph-export.md ids row + pointer (en/zh/ja), todo.md item replaced by the open @path item.
- Format: bumped to 13 in d851b2859 (PM decision). Open: the program:NAME@path collision (todo.md) is a separate PM task.

## Notes for others
- 2026-12-23 14:16 pm: dispatched from main 10d348720 (free slot after T0160).
- 2026-12-23 14:52 pm: 56869ddde verified; decisions: bump graph FORMAT to 13 (sent back), claims parser.rs/graph-export.md confirmed; program:NAME@path collision -> T0338 (high, AI indexer).
- 2026-12-23 14:55 pm: d851b2859 verified (FORMAT 13); to rules-reviewer (graph ids are what the indexer keys on). T0338 dispatched from this branch meanwhile.
- 2026-12-23 15:00 pm: review handed back. Decisions: overload ids keyed by signature (ordinal only for identical signatures); coverage ids follow graph ids; same-file duplicates ~n, cross-file @path (T0338). Findings 4-6 and doubts sent too. Note relayed to T0338.
- 2026-12-23 15:25 pm: 87145747e verified; RETURNING left out of signatures accepted (EC 6.4 LR p. 112). Joint review with T0338 after T0338 merges this.
- 2026-12-23 15:37 pm: 854aa3d87 verified (merge of T0002 87145747e; clean, trailers); joint review T0002+T0338 dispatched.
- 2026-12-23 15:41 pm: joint review findings 1-3 to be fixed now (path canonicalization, drill ids equal full ids, escape @), plus 2 tests; sent to T0338 author.
- 2026-12-23 15:47 pm: ed800c5c4 verified (4 findings fixed, tests added); ready-to-merge together (batch 231). Drill timing follow-up -> T0348.
- 2026-12-23 15:48 pm: in batch 231.
- 2026-12-23 16:01 pm: merged in batch 231 (main 445a59191, pushed).
