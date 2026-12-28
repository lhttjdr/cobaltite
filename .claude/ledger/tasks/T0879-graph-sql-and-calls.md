---
id: T0879
title: Data flow - Pro*COBOL blocks and CALL, GLOBAL and EXTERNAL across calls, INVOKE, SET ADDRESS OF, Db2 FINAL TABLE
short: 数据流：Pro*COBOL、跨程序
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0879-graph-sql-calls
branch: t0879-graph-sql-calls
depends: [T0867, T0878]
claims: []
size: L
estimate_h: 4
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 4, 10, 18, 19, 20, 21 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Time

- 2026-12-29 03:50 → (open) runtime-engineer

## Log

## Result

## Note of the PM

Defect 20: also INVOKE ... RETURNING in Micro Focus, `defect` row RIF-027 of design/cases/returning-item-flow.tsv; RM/COBOL GIVING is by reference too.

Also DFL-300 and DFL-011 (known limit of design/dataflow.md): FROM of PERFORM VARYING and the first test are one node, so the test gets the writes before FROM, an edge too many and a common one (two loops over the same item). Take them apart; then the sentence in docs/ai/graph-export (en, zh, ja) goes.
