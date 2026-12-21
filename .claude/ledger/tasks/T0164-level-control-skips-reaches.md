---
id: T0164
title: "graph --level control skips computing REACHES (no format change)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 19
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0164-level-control
branch: t0164-level-control
depends: [T0145]
claims: [crates/cobaltite-graph (level handling), apps/cobaltite-cli graph tests, docs/{,zh/,ja/}performance.md]
evidence: [tasks/T0156-reaches-output-format.md Result step 1: 10k 7.45 s / 4.8 GB -> ~3.6 s / 1.8 GB]
commits: [c36d31aaa]
updated: 2026-12-22 04:11
---

## Brief

With `--level control`, REACHES are computed and then filtered; skip computing them. Output of every level must stay byte-identical (tests); measure before/after at 3k/10k; performance.md en/zh/ja.

## Time
- 2026-12-22 03:57 → 04:01 runtime-engineer (4 min)
- 2026-12-22 04:04 → 04:11 runtime-engineer (7 min)
- 2026-12-22 04:16 → 04:24 reviewer (8 min)

## Log

- 2026-12-22 pm: created from T0156 step 1
- 2026-12-22 03:57 runtime-engineer: started; level handling is in apps/cobaltite-cli/src/analyze.rs (analyze --level), REACHES from cobaltite-graph data::reaches
- 2026-12-22 04:01 runtime-engineer: edits done, uncommitted (untested): cobaltite-graph unit_with/build_with(with_reaches), data::build skips reaches(); cobaltite-backend graph_with (small additive, unclaimed path, no other claim); analyze passes level==Full, filter_control_lines removed (summary also skips REACHES: its filter dropped them anyway); new test graph.rs control_level_is_full_without_reaches (12 fixtures, plain units byte-equal to full minus REACHES). Measurement script tools/ai-loop/t0164/measure.sh + change.patch (uncommitted: builds before/after, 3k/10k x full/control/summary, times + cmp of graph.ndjson and units). Waiting for EC2 (box terminated by another task, PM asking user). progress 55 (code+test written; left: EC2 test, measure, performance.md en/zh/ja, commit)
- 2026-12-22 04:06 runtime-engineer: EC2: check --workspace --tests 0 warnings; cli --test graph 28 passed, 0 failed (2 ignored), new test included
- 2026-12-22 04:09 runtime-engineer: measure.sh (before = origin/main build, after = change) 3k x8, 10k x8, levels full/control/summary: graph.ndjson + units identical before/after for every level (manifest differs only by binary hash/unit keys); 10k control 7.57 -> 3.40 s, 4.76 -> 1.81 GB; summary 7.25 -> 3.25 s; full unchanged
- 2026-12-22 04:11 runtime-engineer: docs performance.md + graph-export.md en/zh/ja; committed c36d31aaa; EC2 target/release, tmp, corpora removed; ec2.md line removed (box left up, PM terminates). progress 100 (all brief steps done)

- 2026-12-22 04:24 reviewer: verdict APPROVE c36d31aaa. reaches() only pushes REACHES edges (edge ids are FNV hashes of the id, not counters), so skipping it changes no other line; USES/PASSES/sql_edges untouched; summary filter drops REACHES anyway; no other caller of graph()/unit() changed (loop_phases example stays full); upper layer refuses a base of another level (analyze.rs:1263), key_of has no level but reuse happens only within one level. Test compares plain unit strings of all 12 fixtures exactly. Minor: summary level and links/manifest not pinned by a test; Control arm duplicates Full (analyze.rs:741); pre-existing doc line 'APOC ids e1, e2' (graph-export.md:616) contradicts edge_key hashes (not this commit).

## Result

Commit c36d31aaa on t0164-level-control: cobaltite_graph::unit_with/build_with(with_reaches) and data::build skip reaches(); CobaltiteBackend::graph_with (additive; graph() unchanged); analyze computes REACHES only for --level full (control filter removed; summary also benefits).
Tests: EC2 cargo check --locked --workspace --tests 0 warnings; cargo test -p cobaltite-cli --test graph 28 passed / 0 failed / 2 ignored; new control_level_is_full_without_reaches (12 fixtures).
Byte identity vs origin/main binary on 3k/10k corpora, all three levels: graph.ndjson and units identical.
Numbers (8 programs each, mean of 2): control 3k 1.74 -> 1.52 s, 10k 7.57 -> 3.40 s / 4.76 -> 1.81 GB; summary 10k 7.25 -> 3.25 s / 4.75 -> 1.83 GB; full unchanged.
Docs: docs/{,zh/,ja/}performance.md new section "Time of the control and summary levels"; docs/{,zh/,ja/}graph-export.md one paragraph in "Control level" (outside claims, docs of the same feature).
Uncommitted in worktree: tools/ai-loop/t0164/ (measure.sh, change.patch), measurement only.
Open: none. 30k not measured (not in brief).

## Notes for others
- 2026-12-22 PM: user decision "改新格式，先做 --level control 那一步": dispatched from origin/main 2d5801fae.
- 2026-12-22 PM: review approved (04:24); ready-to-merge. Minor follow-ups relayed to T0166 (summary/links/manifest test, graph-export.md:616 APOC id wording). Do not merge tools/ai-loop/t0164/ (uncommitted).
