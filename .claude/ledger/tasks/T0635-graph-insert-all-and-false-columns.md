---
id: T0635
title: "Graph: INSERT ALL / FIRST has no edge to its target tables; SYSTIMESTAMP and PL/SQL variables become columns read"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0631
claims: crates/cobaltite-graph/src/sql.rs, crates/cobaltite-graph dataflow.rs (collect_tables), apps/cobaltite-cli/tests/graph.rs, docs/ai/graph-export/README.md
---

## Brief

Older defects found in the review of T0631; the indexer reads these edges.
1. INSERT ALL / FIRST INTO T1 (A) ...: T1 has no table edge and T1.A no column edge (collect_tables in dataflow.rs).
2. SYSTIMESTAMP (and the other functions without parentheses of the SQL Language Reference) and the variables and parameters declared in a PL/SQL block become READS of columns of the only table.
Tests per case next to the column tests; docs en/zh/ja. Can go with T0633.

## Time

## Notes for others
- 2026-12-26 03:47 pm: created from the review of T0631.
