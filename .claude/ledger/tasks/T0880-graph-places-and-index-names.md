---
id: T0880
title: Data flow - overlap by place, group writes, INITIALIZE, index-names, screens, DEPENDING ON
short: 数据流：重叠、INITIALIZE
after: [T0879]
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0880-overlap
branch: t0880-overlap
depends: [T0878]
claims: [crates/cobaltite-graph/src/data.rs, crates/cobaltite-semantics/src/uses.rs]
size: L
estimate_h: 4
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 5, 8, 11, 12, 13, 17, 22, 23, 24, 25 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Log

## Time

- 2026-12-29 11:22 → (open) runtime-engineer

## Result

## Added by the PM

Defect 15 of T0873: XML PARSE performs its processing procedure once in the flow, so what one event leaves does not reach the next.
