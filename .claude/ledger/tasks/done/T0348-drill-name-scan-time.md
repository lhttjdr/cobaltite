---
id: T0348
title: "analyze --program: measure the cost of the project-wide name scan (T0338) and keep drill fast (cache names per file hash)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 31
progress: 100
state: merged
worktree: ../koopa-rs-t0348-drill-name-scan
branch: t0348-drill-name-scan
depends: [T0338]
claims: [apps/cobaltite-cli/src/analyze.rs, apps/cobaltite-cli/tests/graph.rs, crates/cobaltite-backend/src/lib.rs, docs/graph-export.md]
commits: [a7ad6bb35, 6e3626d5b]
evidence: tasks/T0338-graph-duplicate-program-ids.md (Result, Open)
updated: 2026-12-23
---

## Brief

Since T0338 (ed800c5c4), drill (`analyze --program X`) parses every other program file of the project for its program names so `@<unit>` ids equal the full graph. The proj100 drill timing table in docs/graph-export.md predates this. Remeasure on EC2 (proj100 and a large project). If drill time grows notably, make the names come from the incremental cache (keyed by source/copybook/option hashes, as the indexer path does) so unchanged files are not reparsed; ids must stay equal to the full graph. Update the table in en/zh/ja; tests for cache hit/miss and id equality.

## Time

- 2026-12-23 16:02 → 16:16 (14 min) runtime-engineer
- 2026-12-23 16:16 → 16:20 (4 min) reviewer
- 2026-12-23 16:20 → 16:26 (6 min) runtime-engineer
- 2026-12-23 16:28 → 16:35 (7 min) runtime-engineer

## Log

- 2026-12-23 pm: created from T0338 Open.
- 2026-12-23 16:02: started; reading T0338 Result and analyze.rs.
- 2026-12-23 16:05: drill called shared_names_of = top_program_ids parse of every program file, no cache. Plan: per-file name cache in <root>/.cobaltite-analyze/names.json (the kept path already excluded from key listings), key = index_cache::key_of with ReadInputs. Backend top_program_ids had to return ReadInputs (cobaltite-backend lib.rs, unclaimed by any task; added to claims, as graph.rs).
- 2026-12-23 16:07: EC2 check -p cobaltite-cli -p cobaltite-backend --tests: 0 warnings. graph tests (drill/duplicate/coverage filter): 8/8.
- 2026-12-23 16:10: --test graph 43 passed, 2 ignored (ArcadeDB); cargo check --locked --workspace --tests: 0 warnings, 0 errors.
- 2026-12-23 16:14: measured on EC2 (release, -j 32, write-corpus projects without cobaltite.toml): proj100 drill cold 5.54 s / warm 2.31 s / one changed 3.28 s / after full 2.33 s, full 5.90 s; 1000 programs cold 23.70 s / warm 3.24 s / one changed 4.10 s. Docs table en/zh/ja; old table kept as "before".
- 2026-12-23 16:15: commit a7ad6bb35. EC2 line removed; box left up (T0337, T0351 in use). progress 100 (code, test, docs, measurement done).

- 2026-12-23 16:20 reviewer: a7ad6bb35 reviewed, changes needed. (1) TOCTOU: names.json key is computed after the parse (keep_names at the end of the whole base run; shared_names_of after top_program_ids), so a file edited during the run is cached as new key + old names and later drills give a wrong @unit silently. (2) zh/ja graph-export.md: the new paragraph has no blank line (joined to the previous one, line break inside CJK). Doubts: base runs and run --coverage now write .cobaltite-analyze into the project (read-only trees warn every run; no reset or .gitignore note); skipping kept in listing depends on an absolute-path prefix match; valid-JSON hand edits are trusted (by design, pinned by the test). Key coverage (settings, tool, copybooks, listings, variables), corrupt-file rebuild, tmp+rename, removed units: OK.
- 2026-12-23 16:25 runtime-engineer: review fixes written, UNCOMMITTED, untested (box ended). (1) TOCTOU: index_cache::unchanged_since(job, read, since): source, read/probed files, listed folders, grammar dir must have mtime <= since - FILE_TIME_LAG (20 ms; fs time lags the clock). Applied to the names cache (shared_names_of: since before the parse; keep_names: since before analyze_indices in write_base), the manifest key in analyze_unit (None if changed during the parse) and the export cache Kept::save (since = Kept::load time). Tests: index_cache.rs tests::unchanged_since_the_parse; analyze.rs name_cache_test::a_file_edited_during_the_parse_is_not_kept; graph.rs drill_names_from_the_cache sleeps 50 ms before each drill. (2) zh/ja blank line before the drill-ids paragraph; "comment line added at the end" in en/zh/ja. (3) docs en/zh/ja: <root>/.cobaltite-analyze, reset by deleting it, .gitignore, read-only tree warns each run and parses all files (same ids), a matching-key entry is trusted as is; the change-during-parse rule under "Units, keys and the manifest". Risk: a test that writes a file and analyzes it within 20 ms gets no key for it.
- 2026-12-23 16:25 runtime-engineer: INCIDENT: a shell quoting mistake while writing this log ran cargo test/check locally in the main checkout (C:/Users/lhttjdr/Workspace/koopa-rs, cwd was the ledger). It ended at "no test target named export"; it added about 67 MB (1,455 files) to the existing target/ (3.3 GB, there since 01:21). No cargo/rustc left running. Not deleted: the user/PM decides.
- 2026-12-23 16:35 runtime-engineer: box i-0a8a92acdd62c27b7. First run: graph incremental_added_program_beside_copybook and project index_kept_between_runs/index_key_has_* failed: the 20 ms slack flagged files a test writes just before running. Fixed: strict "time after the start of the parse" (no slack); the few ms of file-time lag after the start are documented as not handled; unit tests settle before the edit; the 50 ms sleep in drill_names_from_the_cache removed. Then: bin unit tests 2/2; graph 43 passed 2 ignored and project 5/5, three runs each; analyze_sources 7, bad_bytes 4, coverage 9, lint 11, unit_test 7 all pass; workspace check 0 warnings. Commit 6e3626d5b. EC2 line removed, box left up.

## Result

- Review fixes (6e3626d5b): index_cache::unchanged_since: a key is kept only if the source, files read/probed, listed folders and grammar folder are no newer than the start of the parse; used by the name cache, the manifest key (analyze_unit) and the export cache (Kept::save). Open: edits in the few ms that file times lag the clock (Linux up to 4 ms) after the start can go unseen (documented). Docs: cache location, reset, .gitignore, read-only, trusted entries; zh/ja paragraph break.

- Drill (`analyze --program`) and `run --coverage --project` take the names of the other program files from `<root>/.cobaltite-analyze/names.json` (per unit: key from index_cache::key_of + read inputs, names, found_in run); unchanged files not parsed, removed units dropped, written only on change (tmp + rename). A base run that parses every unit (any level, no --program) fills it, so drills after a summary/control scan parse no other file. Upper layers do not write it.
- Backend: `CobaltiteBackend::top_program_ids` now returns `(Result<Vec<String>>, ReadInputs)` (only caller analyze.rs).
- Test: graph.rs `drill_names_from_the_cache` (no rewrite when unchanged, hand-edited cached name is used = hit, changed file reparsed with new run, PROGRAM-ID taken from another file -> both @unit and unit bytes equal to full graph, also after a full run, removed file leaves cache and ids plain).
- Measured: 1000 programs drill 23.70 s without cache -> 3.24 s with; table in docs/graph-export.md en/zh/ja.
- Open: the measurement projects had no cobaltite.toml (default settings), unlike the older proj100 numbers (MF/Pro*COBOL settings); the old table is kept and labelled. Drill peak memory 1.4-1.5 GB at -j 32 is the same with a current cache, so it is not the name scan; probably the units that mention PGM0000 (callers pass file_has_program_id and are analyzed in full). Not checked.

## Notes for others
- 2026-12-23 16:25 runtime-engineer: waiting for box; exact commands in the final report (also: unit tests in --bin cobaltite, graph and project test files, workspace check).
- 2026-12-23 16:01 pm: dispatched from main 445a59191; test at the next batched box start.
- 2026-12-23 16:16 pm: a7ad6bb35 verified; review dispatched.
- 2026-12-23 16:19 pm: review findings 1-2 + docs on cache sent back; test at next box.
- 2026-12-23 16:28 pm: box i-0a8a92acdd62c27b7 ready; testing the uncommitted fixes.
- 2026-12-23 16:35 pm: 6e3626d5b verified (graph/project 3x green, 0 warnings); ready-to-merge. Remaining few-ms mtime window is documented as not handled.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
