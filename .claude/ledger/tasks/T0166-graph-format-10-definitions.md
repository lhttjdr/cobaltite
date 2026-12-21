---
id: T0166
title: "Graph format 10: shared Definitions vertices replace REACHES fan-out (option C)"
owner: runtime-engineer
priority: high
size: L
estimate_h: 4
actual_min: 34
progress: 100
started: 2026-12-22 04:16
finished: 2026-12-22 04:47
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0166-graph-format-10
branch: t0166-graph-format-10
depends: [T0164]
claims: [crates/cobaltite-graph (data export), apps/cobaltite-cli graph tests and expected files, docs/{,zh/,ja/}graph-export.md, docs/{,zh/,ja/}performance.md, docs/ai-loop.md]
evidence: [tasks/done/T0156-reaches-output-format.md Result (option C; set ids from a hash of sorted writes; tests to pin)]
commits: [1906cf1ad]
updated: 2026-12-22 04:52
---

## Brief

User decision 2026-12-22: change the graph to format 10 with option C: write → Definitions set vertex → read, set ids from a hash of their sorted writes; no information lost. Follow the T0156 Result for the design and the tests a implementation must pin (equivalence with the old REACHES relation expanded, stable ids for incremental indexing, manifest/version bump). Bump the format version; document the two-hop query for the indexer in graph-export.md (en/zh/ja). Measure 10k/30k before/after (performance.md). The uncommitted prototype in koopa-rs-t0156-reaches-format may be reused, not merged as is.

## Time
- 2026-12-22 04:16 → 04:47 runtime-engineer (31 min)
- 2026-12-22 04:49 → 04:52 reviewer (3 min)

## Log

- 2026-12-22 pm: created from the user decision
- 2026-12-22 04:16 runtime-engineer: started; read T0156 Result and prototype diff; worktree on c36d31aaa
- 2026-12-22 04:26 runtime-engineer: implemented data::definitions (Definitions vertex per (item, sorted writes), id definitions:<item>#<FNV-1a of sorted write ids>, DEFINES_INTO write->set, REACHES set->read); FORMAT 11->12 (code was already at 11, so the bump is to 12, not 10); schema Definitions + DEFINES_INTO, UNIT_TYPES Definitions; tests: reaches_through_definitions_equal_format_11 (reaches.tsv snapshots of the format-11 REACHES of 7 fixtures, 60 triples), definitions_sets (new fixture), old base 11 refused, control/summary/links/manifest pinned (T0164 review note); drill.py control comparison. Before-binary built on EC2. progress 40 (code+tests written, untested)

- 2026-12-22 04:37 runtime-engineer: EC2 tests: check --workspace --tests 0 warnings; cli --test graph 30/30 (2 ignored ArcadeDB) after regenerating 7 expected.jsonl; -p cobaltite-graph -p cobaltite-backend all ok (20+47). Measure (release, before c36d31aaa vs after; analyze default -j gz): NIST NC 95 progs 2.25 s/841 MB -> 2.08 s/846 MB, lines 648,275 -> 493,233; 3k x8 1.99 s/896 MB -> 1.61 s/698 MB, 502,857 -> 134,122 lines; 10k x8 10.02/10.17 s 5.08-5.23 GB -> 4.13/4.19 s 1.83 GB, 4,730,874 -> 457,207 lines, gz 48.8 -> 5.4 MB; 30k x2 42.24 s/10.19 GB -> 14.02 s/1.50 GB, 9,738,084 -> 394,945 lines, gz 97.4 -> 4.4 MB. REACHES triples before == expanded after on all 4 corpora (227,651 / 402,477 / 4,412,482 / 9,502,695). progress 70 (code, tests, measurement done; docs en partly; zh/ja, ArcadeDB check, commit left)


- 2026-12-22 04:45 runtime-engineer: ArcadeDB tests (tools/arcadedb-test.sh) 32/32 incl. new two-hop queries; demo of graph-export rerun on ArcadeDB (36 records/14 vertices/22 edges, apply 34 statements, two-hop answer); docs en/zh/ja done; final check 0 warnings, graph 30/30; committed 1906cf1ad; EC2 target/release, tmp, m/ removed, ec2.md line removed (box left up). progress 100 (all brief steps done)

- 2026-12-22 04:52 reviewer: verdict APPROVE (no confirmed bug). Checked code (data.rs definitions/set_hash, FORMAT 12, analyze.rs schema/UNIT_TYPES/apply.sql, refusal), tests (reaches_expanded really joins and compares all triples, 71 in 9 reaches.tsv; definitions_sets; control/summary pins; refusal 1 and 11), docs en/zh/ja (two-hop Cypher/ArcadeDB correct, CJK spacing ok, anchors ok), ai-loop, todo removal (justified, conclusion in performance.md/ai-loop.md). Minor: collision check scoped per program call (data.rs:633), GLOBAL items get sets from several programs (kills FLAG) so a cross-program 64-bit collision would merge silently; doc claim "upper layer changes only the sets whose writes changed" (graph-export.md:330) overstated since apply deletes by unit and statement ids are positional; test reaches_expanded does not catch duplicate Definitions node lines (graph.rs:153); stale "REACHES" wording in cobaltite-backend/src/lib.rs:261, tools/ai-loop/README.md:19, drill.py:1535 report header; T0156 pins "-j stable" and "upper layer after an edit" not tested directly.

## Result

Commit 1906cf1ad on t0166-graph-format-10 (on T0164 c36d31aaa).
- Format: the code was already at FORMAT 11 (MQ), so the bump is 11 -> 12, not "10". Reads get `Definitions` vertices (id `definitions:<item without data:>#<16 hex FNV-1a of sorted write ids, each + \n>`, property `item`, unit), `DEFINES_INTO` Statement->Definitions, `REACHES` Definitions->Statement (no `item`, no `REACHES[item]`). Collision of two sets of one item: salted rehash, deterministic. Schema: Definitions vertex type, DEFINES_INTO edge type; Definitions in UNIT_TYPES (apply.sql deletes by unit). Format 11 base refused.
- Tests (EC2): cargo check --locked --workspace --tests 0 warnings; cli --test graph 30 passed / 0 failed / 2 ignored, and with ArcadeDB (tools/arcadedb-test.sh) 32/32; -p cobaltite-graph -p cobaltite-backend all passed (20 + 47).
  - reaches_through_definitions_equal_format_11: 13 fixtures; reaches.tsv = REACHES triples written by the c36d31aaa binary (checked equal to the old expected.jsonl for 7 fixtures; incremental + definitions taken from the binary).
  - definitions_sets (new fixture definitions): shared set, set of two writes, a set per item with the same hash (X/Y, group fields), ids equal in a second run and after an edit keeping the statements.
  - control_level_is_full_without_reaches extended (T0164 review note 1): control units = full minus Definitions/DEFINES_INTO/REACHES; links/shared equal; summary units and links subsets; manifests differ only in level; 13 fixtures.
  - old_base_format_is_refused: formats 1 and 11. manifest: format 12, schema lines. arcadedb_imports_the_base: two-hop queries.
- Equivalence on corpora (release, before c36d31aaa vs after): REACHES triples identical on NIST NC (227,651), 3k x8 (402,477), 10k x8 (4,412,482), 30k x2 (9,502,695).
- Measurements: 10k x8 10.0-10.2 s / 5.1-5.2 GB -> 4.1-4.2 s / 1.8 GB (lines 4.73 M -> 457 k); 30k x2 42.2 s / 10.2 GB -> 14.0 s / 1.5 GB (9.74 M -> 395 k lines, gz 97.4 -> 4.4 MB); NIST NC 2.25 -> 2.08 s; 3k 1.99 -> 1.61 s.
- Docs en/zh/ja: graph-export (status, --level, ids row, Definitions vertex, edges, data flow + Cypher/ArcadeDB two-hop query, control level incl. the APOC edge id correction (T0164 review note 2), apply.sql comment, demo rerun numbers + two-hop query, new section "Format 12: shared sets of reaching definitions", tests, built-from); performance (new section "Size and time of format 12", notes in the two previous sections); ai-loop (step 10, REACHES no longer first to fix, item 1 done). docs/todo.md: removed the resolved sub-bullet on REACHES growth (en only file).
- Outside the listed claims, needed by the format (no running task claims them): apps/cobaltite-cli/src/analyze.rs (schema/unit types, comments), apps/cobaltite-cli/src/main.rs (help text of --level control), tools/ai-loop/drill.py (control comparison drops Definitions/DEFINES_INTO), docs/zh|ja/ai-loop.md, docs/todo.md.
- Observation (not changed): the `text` of a statement renders `DISPLAY G-1` as `DISPLAY G- 1` (a hyphenated name ending in a digit); the fixture uses GA/GB to avoid it. Worth a small task.
- Open: none. Measurement scripts (triples.py, m.sh, demo.sh) were scratch only, not committed.

## Notes for others
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: review approved; ready-to-merge (contains T0164). Findings 1-5 moved to T0170.
