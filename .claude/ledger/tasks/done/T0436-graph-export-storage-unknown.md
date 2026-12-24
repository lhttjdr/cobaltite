---
id: T0436
title: "Graph/indexer JSON: withhold offsets and lengths at versions whose storage rules are not known"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 22
progress: 100
state: merged
worktree: ../koopa-rs-t0436-graph-export-storage-unknown
branch: t0436-graph-export-storage-unknown
depends: [T0425]
commits: [43f149e37, fe85860dd, 684810a98]
claims: [crates/cobaltite-graph/src/data.rs, crates/cobaltite-backend (graph)]
---

## Brief

The graph export (CobaltiteBackend::graph, cobaltite_graph data.rs "offset") still writes offsets and lengths at versions whose storage rules are not known; the indexer (priority 1) reads that JSON. After T0425 merges, use the same source (cobaltite_project::storage_unknown, Semantics.storage_unknown) so analyze/export/index omit offsets and lengths there and carry the reason (a field the indexer can read), with a test comparing MF:3.0 and MF:11.0 (HRLHLHPDF40Q as in T0425) and the JSON schema docs in en/zh/ja. Source: tasks/T0425-lsp-gui-storage-unchecked.md (Notes 05:13).

## Time
- 2026-12-25 06:31 → 06:46 runtime-engineer (15 min)
- 2026-12-25 06:47 → 06:54 runtime-engineer (7 min, review follow-ups)

## Log

- 2026-12-25 05:13 pm: created from T0425's note; high because the indexer consumes it.

- 2026-12-25 06:39 runtime-engineer: code+docs done (graph Source.storage_unknown; DataItem unknown storage-rules, Program storage_unknown, method ids G?; FORMAT 14; docs graph-export README + dialect-versions en/zh/ja); progress 60 (code+docs, tests pending). Running check + tests on EC2.
- 2026-12-25 06:46 runtime-engineer: EC2 workspace check 0 warnings; graph+backend all ok; cli graph 45/45 (2 ignored) incl. storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q and group_parameter_of_unknown_size_is_g_question_mark; analyze_sources 7/7, bad_bytes/mq_mode/line_endings/semantics ok; manual_pages 3/3. Commits 43f149e37 fe85860dd. target/tmp removed.
- 2026-12-25 06:49 reviewer: PASS (43f149e37 fe85860dd vs c61865725). No guessed size left in cobaltite-graph (data.rs layout gated; ids.rs G? for no layout and for unknown rules; mq.rs offsets are MQ structure constants); OVERLAPS/REACHES use tree spans and REDEFINES/RENAMES, not bytes; the only graph callers are backend graph_shared and the example, both pass storage_unknown; run.rs program_ids_in (sizes=true) is unreachable at such versions since run refuses them (run.rs:122/174). Format-13 base refusal reached by old_base_format_is_refused; storage_unknown, DataItem and G? doc claims pinned by the two new graph.rs tests; FORMAT 14 in const, tests and en/zh/ja titles (ai-loop.md 'format 13' is history). en/zh/ja in step. T0429 overlap: backend lib.rs adjacent hunks (285, 304) and units.md line 5 only; textual, no semantic clash. Doubts (no fix needed): overloads differing only by group size become show(G?) and show(G?)~2 at such versions (order-dependent, undocumented); README's nav link list now sits under the new '### Storage rules not known' heading (en/zh/ja); 'the edges stay' is not asserted by a test.
- 2026-12-25 06:54 runtime-engineer: review follow-ups 684810a98: edges at MF:3.0 asserted equal to MF:11.0 (+labels); overloads_by_group_size_follow_their_order_where_the_storage_rules_are_not_known_hrlhlhpdf40q pins show(G?)/show(G?)~2 by order; docs en/zh/ja note + section moved before Unknown, TOC entry, link list back at end. cli graph 46/46 (2 ignored), cli check 0 warnings, manual_pages 3/3.
## Result

43f149e37, fe85860dd on t0436-graph-export-storage-unknown (on T0425 c61865725). cobaltite_graph::Source.storage_unknown (from cobaltite_project::storage_unknown, set by CobaltiteBackend::graph_shared): Program gets storage_unknown (reason text); DataItem gets unknown [storage-rules] and no offset/length/offset_varies/assumed; method ids give a group parameter as G? (also where the layout cannot be told, before G0). FORMAT 13 -> 14 (base of 13 refused). Docs: graph-export README new section Storage rules not known + Program/DataItem rows + format titles (README, arcadedb, speed, units line 5 only), dialect-versions bullet; en/zh/ja. Merge note: units.md only the title line touched (T0429 edits that file). Follow-ups 684810a98: edges pinned at MF:3.0; G? overload order pinned and documented.

## Notes for others
- 2026-12-25 06:30 pm: dispatched, branched from T0425 tip c61865725 (ready-to-merge). Box up (approved round 06:18).
- 2026-12-25 06:38 pm: note from T0429 review: any new cobaltite_graph::Unit literal needs the warnings field once T0429 merges; graph_shared (backend lib.rs ~285-320) is touched by both.
- 2026-12-25 06:46 pm: 43f149e37 fe85860dd reported; review dispatched.
- 2026-12-25 06:49 pm: review pass; 2 small follow-ups sent (edges test; G? overload order documented+tested; link list placement).
- 2026-12-25 06:54 pm: 684810a98 checked (tests + docs only); ready-to-merge.
- 2026-12-25 07:19 pm: merged in batch 249 (main 76f821b9c), moved to done.
