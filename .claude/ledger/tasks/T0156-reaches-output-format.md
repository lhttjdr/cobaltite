---
id: T0156
title: Proposal to shrink the REACHES output of the graph (design only)
owner: runtime-engineer
priority: 1
size: M
estimate_h: 4.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0156-reaches-format
branch: t0156-reaches-format
depends: [T0145]
claims: [none: no product code or docs change; measurement scripts only in the worktree, uncommitted or under tools/ if worth keeping]
evidence: [tasks/T0145-graph-reaches-cubic.md Result (30k: 4.8M graph lines, analyze 43 s, 10 GB), tasks/done/T0113-* (latency numbers), docs/graph-export.md REACHES (lines ~58, 216, 300-303), docs/ai-loop.md]
commits: []
updated: 2026-12-22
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
- 2026-12-22 03:35 → (open) runtime-engineer

## Log

- 2026-12-22 03:35 runtime-engineer: started; reading T0145/T0113 results, docs/graph-export.md, crates/cobaltite-graph/src/data.rs

## Result

## Notes for others
