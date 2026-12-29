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
actual_min: 13
progress: 45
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
- 2026-12-29 11:35 runtime-engineer: defects 5, 12, 13, 17 and the subscripts and parts of 22 written, with rows, tests and docs; NOTHING compiled or tested (no machine); patch, not committed

## Time

- 2026-12-29 11:22 → 11:35 runtime-engineer (13 min)
- 2026-12-29 11:34 → (open) runtime-engineer

## Result

Patch: `/home/demo/.cobaltite/patches/batch295/t0880.patch` on 0c0a57342 (branch t0880-overlap, uncommitted). Not compiled.

- `semantics/src/initialize.rs` (new): which items INITIALIZE sets. `uses.rs`: with REPLACING or VALUE one use for each of these; `counts_of_tables`: the DEPENDING ON item as an implicit read.
- `graph/src/pieces.rs` (new), `data.rs`, `shared.rs`: writes and reads have bytes; writes are cut into pieces, one bit each.
- Rows expected `ok` but not seen: DFL-009, 010, 012, 013, 064, 065, 066, 067, 069, 072, 074, 128, 169, 204, new 600 to 611. In 064 and 204 the expectation is now `ir:OC`, as the statement does not name OC.
- FORMAT stays 23 (lib.rs: it rises for a new shape or value, not for a corrected result).

With a machine: `cargo check --workspace --tests`; tests of semantics, graph, lint; cli graph_cases, graph, calls, check_for, lint, json, analyze_sources; rules design_cases, manual_pages, docs_contents; `tests/graph/data/expected.jsonl` changes and must be read by hand; time and memory of the graph of the largest program against before, as there are more bits.

Left: 8 (screens, CRT STATUS), 11 (index-names), 22 (count of PERFORM n TIMES, PERFORM from two places), 23 (FUNCTION LENGTH), 24 (paragraph not reached), 25 (README on `update`), USE GLOBAL (289). Defect 15 of T0873 (XML PARSE) is in batch294 by its docs (`loop`); not run here. No commit for each defect: 5, 12, 13 and 22 are one change of `data.rs`.

## Added by the PM

Defect 15 of T0873: XML PARSE performs its processing procedure once in the flow, so what one event leaves does not reach the next.
