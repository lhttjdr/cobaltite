---
id: T0633
title: "OpenESQL UPDATE ... FROM: the grammar skips the FROM in SET, so its tables and columns have no edge in the graph"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0631, T0624
claims: crates/cobaltite-grammars/kg/SQL.kg (updateStatement), crates/cobaltite-graph/src/sql.rs, apps/cobaltite-cli/tests/graph.rs, docs/ai/graph-export/README.md
---

## Brief

From T0631 (point 3). Parse the FROM (and joins) of UPDATE for the databases of OpenESQL that have it, by what the Micro Focus manual says is passed to the database; check first that Pro*COBOL still refuses or passes it as before. Then the graph: tables and columns read through it, with tests next to columns_of_update_with_other_tables; docs en/zh/ja. Golden full.

## Time

## Notes for others
- 2026-12-26 03:45 pm: created from T0631.
- 2026-12-26 03:47 pm: from the review of T0631: until the FROM is read, the export has no mark that something is left out; put a reason in the statement's unknown for whatever stays uncovered.
- 2026-12-26 03:48 pm: IS DISTINCT FROM is not in SQL.kg (skipped text, its column has no edge): add it with the UPDATE ... FROM change.
