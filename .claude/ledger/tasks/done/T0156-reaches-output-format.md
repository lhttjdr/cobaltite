---
id: T0156
title: Proposal to shrink the REACHES output of the graph (design only)
owner: runtime-engineer
priority: 1
size: M
estimate_h: 4.5
actual_min: 16
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0156-reaches-format
branch: t0156-reaches-format
depends: [T0145]
claims: [none: no product code or docs change; measurement scripts only in the worktree, uncommitted or under tools/ if worth keeping]
evidence: [tasks/T0145-graph-reaches-cubic.md Result (30k: 4.8M graph lines, analyze 43 s, 10 GB), tasks/done/T0113-* (latency numbers), docs/graph-export.md REACHES (lines ~58, 216, 300-303), docs/ai-loop.md]
commits: []
updated: 2026-12-22 03:51
---

## Brief

User decision 2026-12-22: "开，先出方案". Produce a proposal, not a format change.

After T0145, the remaining time and memory of `analyze` scale with the number of REACHES edges written, which grows with the square of program size (30k lines: 4.8M graph lines, ~10 GB for two programs). The user's indexer reads this JSON (CFG/DFD, incremental; docs/ai-loop.md, docs/graph-export.md).

Deliver, in the Result section:
1. Measured breakdown on the T0113/T0145 corpora (3k/10k/30k): edge counts by kind, bytes, where time and memory go (building vs serialising vs holding).
2. 2–4 options, for example: def-use per block instead of per statement; one edge per (write, read-block) or per item group; transitive reduction or "reaching through" summaries; an opt-in level (`--level` already exists: control vs data) or a flag that omits REACHES / emits them lazily on query; a compact encoding (ids, interned items, streaming JSON lines).
3. For each: measured or estimated size/time/memory at 30k, what information the indexer loses or must recompute, compatibility (versioned format? manifest keys? incremental hashes), effort.
4. A recommendation, and the test cases a later implementation must pin.
Prototype measurements are welcome; do not commit format changes. EC2 is up and approved for this round (register in ec2.md; ec2.sh t0156-reaches-format '<cmd>'); clean target/release and target/tmp after.

Done: Result filled, task set to review, final message in .claude/rules/handoffs.md format.

## Time

- pm 2026-12-22: 5 min (brief)
- 2026-12-22 03:35 → 2026-12-22 03:51 runtime-engineer (16 min)

## Log

- 2026-12-22 03:35 runtime-engineer: started; reading T0145/T0113 results, docs/graph-export.md, crates/cobaltite-graph/src/data.rs

- 2026-12-22 03:42 runtime-engineer: EC2 release build; tools/ai-loop/reaches_measure.sh + reaches_breakdown.py (uncommitted, worktree) on 3k×8, 10k×8: REACHES 80% of lines at 3k, 93% at 10k; block/record/pair coarsening removes <5%; shared definition sets 12×/32× fewer records. progress 40
- 2026-12-22 03:46 runtime-engineer: NIST NC (96 programs, 116k lines, real code): REACHES 35% of lines; shared sets 3.1× fewer records, 9.7× fewer bytes. progress 55
- 2026-12-22 03:48 runtime-engineer: uncommitted prototype in data.rs (env COBALTITE_T0156=none|pairs|sets) + reaches_modes.sh: 10k×8 full 10.4 s/5.10 GB, none 3.6 s/1.82 GB, pairs 4.0 s/1.80 GB, sets 4.1 s/1.82 GB. Computing REACHES is cheap; writing/holding the lines is the cost. progress 75
- 2026-12-22 03:50 runtime-engineer: PM asked to wrap up; 30k run not started (estimated from 3k/10k + T0145). EC2 target/release, tmp, corpora removed; ec2.md line removed. Result written; state review. progress 100 (proposal complete; 30k values estimated, not measured)

## Result

Proposal (design only; nothing committed). Measurement scripts and the prototype stay uncommitted in the worktree: tools/ai-loop/reaches_breakdown.py, reaches_measure.sh, reaches_modes.sh; prototype switch in crates/cobaltite-graph/src/data.rs (`COBALTITE_T0156=none|pairs|sets`, to be dropped or replaced by the real implementation).

### 1. Measured breakdown (EC2, release, 83f1deacd + prototype; default -j, gzip)

| Corpus | Graph lines | REACHES lines (share) | REACHES bytes (share) | reads with REACHES | writes | fan-in median/max |
|---|---:|---:|---:|---:|---:|---:|
| NIST NC, 96 progs, 116k lines | 648,275 | 227,651 (35%) | 94.1 of 231.9 MB (41%) | 16,372 | 28,871 | 2 / 207 |
| 3k × 8 | 502,857 | 402,477 (80%) | 145.7 of 177.1 MB (82%) | 9,397 | 4,744 | 28 / 207 |
| 10k × 8 | 4,730,874 | 4,412,482 (93%) | 1,600 of 1,700 MB (94%) | 31,851 | 15,624 | 89 / 683 |
| 30k × 2 (T0145) | 4.81 M | ~4.5 M (est. 94%+) | | | | |

- The square: every non-killing write of a storage reaches every read of it (fan-in grows with the program). In the synthetic corpus SQLCA.SQLCODE alone is 134,841 edges per 10k program; then the T1/T2 records.
- Where the time and memory go (10k × 8, `COBALTITE_T0156` prototype):

| Mode | Wall s | Peak RSS | Graph lines | gz bytes |
|---|---:|---:|---:|---:|
| full (today) | 10.40 | 5.10 GB | 4,730,874 | 48.8 MB |
| none (no REACHES computed) | 3.62 | 1.82 GB | 318,392 | 3.9 MB |
| pairs (computed, not written) | 3.99 | 1.80 GB | 318,392 | 3.9 MB |
| sets (option C) | 4.10 | 1.82 GB | 457,207 | 5.5 MB |

  Computing the reaching definitions and the pairs costs 0.4 s and no memory; the other 6.4 s and 3.3 GB are building, cloning (`Graph::lines().cloned()` in `unit()`, the `found` map of Strings), holding and gzip of the 4.4 M lines. NIST: full 2.26 s/855 MB, none 2.03 s/814 MB, sets 2.14 s/819 MB. 3k: full 2.05 s/914 MB, sets 1.63 s/682 MB.
- `--level control` today does not save the time: it filters the lines after building them (10k control 7.45 s/4.79 GB).

### 2–3. Options (records/bytes measured on the REACHES of these corpora by reaches_breakdown.py; 30k estimated)

| Option | 10k × 8 records | NIST records | Info lost | Compat | Effort |
|---|---:|---:|---|---|---|
| today | 4,412,482 (1,600 MB) | 227,651 (94 MB) | – | – | – |
| A compact edge line (no `id`, no end labels) | 4,412,482 (855 MB) | 227,651 (50 MB) | edge `id` (schema, deletes name it) | FORMAT 10 | S |
| B adjacency: one record per (read, item) with its writes, separate file | 31,851 (162 MB) | 16,372 (13.5 MB) | not APOC; ArcadeDB cannot import it, the indexer joins itself | new file in manifest, FORMAT 10 | S–M |
| C shared definition sets: vertex `Definitions` per distinct (item, set of writes); write -DEFINES_INTO-> set -REACHES-> read | 138,815 (16.8 MB) | 72,609 (9.7 MB) | none (lossless: w reaches r for i iff w in set(r,i)); queries take 2 hops | FORMAT 10, schema type + index, manifest key unchanged | M |
| D block→block per item | 4,217,018 | 221,459 | statement precision | | – (useless) |
| E per record (01) instead of item | 4,235,543 | 226,990 | item precision | | – (useless) |
| F per statement pair, items as list | 4,235,543 | 226,482 | | | – (useless) |
| G no REACHES in bulk (skip the computation at `--level control`), on demand per program (`--program` drill or a `reaches` query) | 0 | 0 | bulk REACHES; indexer asks per program | default unchanged | S |

- Coarsening (D/E/F) removes under 5%: the quadratic factor is the set of writes per read, not the granularity.
- C at 30k (estimate from 3k→10k growth, members ×4.5 for ×3.3 lines, exponent ~1.25): ~12k reads + ~50k members + few k sets per program, ~0.13 M REACHES-side records for 30k × 2 instead of ~4.5 M (~35×); analyze 43 s/10.1 GB → about 8–12 s and 2–3 GB (10k ratio: 10.4 → 4.1 s, 5.1 → 1.8 GB). Not measured: the 30k run was cut by the wrap-up.
- C keeps the worst case quadratic only when every read sees a different set; measured sets per program: 3k ~95, 10k ~180, NIST ~83.

### 4. Recommendation

1. Now, independent of format: G's half that needs no format change, i.e. `--level control` skips `reaches()` instead of filtering lines (10k: 7.45 → ~3.6 s, 4.8 → 1.8 GB; output byte-identical to today's control).
2. FORMAT 10 with option C as the `full` REACHES encoding (lossless, 30–95× fewer bytes, ArcadeDB-importable, cost ≈ `none`). Needs the user's/indexer's agreement: queries for "which writes reach this read" become `(w)-[:DEFINES_INTO]->(:Definitions)-[:REACHES]->(r)`. Option B only if the indexer prefers a side file to graph edges; A alone is not worth a format bump.
3. Set ids stable for upper layers: `definitions:<item id>#<hash of the sorted write ids>` (not a counter as in the prototype), so an unchanged program gives the same ids and `--base` diffs stay small.

Tests a later implementation must pin (tests/graph, golden graph):
- equivalence: for the golden graphs and NIST NC, expanding C (join DEFINES_INTO × REACHES) gives exactly today's REACHES triples (write, read, item);
- one write reaching many reads, many writes reaching one read, a set shared by two reads, two items with the same writes (separate sets, as `item` is on the vertex);
- group write killing a child write, a partial (ref-mod/subscript) write not killing, a REDEFINES pair (the reviewer's open T0145 fixtures);
- `REACHES[item]` case disappears (one read edge per item from its own set);
- ids stable across runs and `-j`; upper layer after a one-statement edit changes only the sets of that program;
- `--level control` output byte-identical before/after skipping the computation; its time no longer depends on REACHES;
- schema.sql has `Definitions` and its index; manifest `format` 10 refuses a format 9 base;
- docs/graph-export.md (Edges, Data flow, Control level, sizes) and ai-loop.md in en/zh/ja.

## Notes for others
- 2026-12-22 PM: proposal complete; waiting for the user decision on format 10 option C (Definitions vertices). Step 1 split out as T0164. Uncommitted prototype in the worktree must not be merged.
- 2026-12-22 PM: user decision 2026-12-22: adopt format 10 with option C (Definitions vertices); step 1 = T0164 first, format change = T0166.
