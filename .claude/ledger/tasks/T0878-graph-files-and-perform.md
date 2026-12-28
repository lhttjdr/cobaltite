---
id: T0878
title: Data flow - files (READ, keys, FILE STATUS, records of one FD) and what a PERFORM evaluates later
short: 数据流：文件、PERFORM
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0878-graph-files
branch: t0878-graph-files
depends: [T0871]
claims: [cobaltite-semantics uses.rs dataflow.rs, cobaltite-graph data.rs, docs/ai/graph-export]
size: L
estimate_h: 4
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 1, 2, 3, 6, 7, 9 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Time

- 2026-12-29 01:17 → (open) runtime-engineer

## Log

- 2026-12-29 01:20 runtime-engineer: read uses.rs, data.rs, control.rs; order 1, 2, 3, 6, 7, 9.

- 2026-12-29 01:35 runtime-engineer: table commit 4b238052f, for T0879 to T0881 (review 1 A to E but Pro*COBOL): pool, graph_cases 3 passed, graph and manual_pages without a failure. Base has 2a690a77c merged; FORMAT stays 21 (units.md: corrected results do not raise it).

## Result
