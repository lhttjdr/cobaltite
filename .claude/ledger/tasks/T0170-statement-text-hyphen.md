---
id: T0170
title: "Graph follow-ups: statement text G- 1, Definitions id collisions across programs, stability wording, test gaps"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0166]
claims: [statement text rendering in cobaltite-graph/backend]
evidence: [tasks/T0166-graph-format-10-definitions.md Needs]
commits: []
updated: 2026-12-22
---

## Brief

A statement's `text` in the graph renders `DISPLAY G-1` as `DISPLAY G- 1` (token join inserts a space inside a hyphenated name followed by a digit). The indexer reads this text. Fix at the source (join by original source spans), test with names like G-1, A-1B, numeric literals with signs; regenerate expected files.

## Time

## Log

- 2026-12-22 pm: created from T0166 Needs

## Result

## Notes for others

- From the T0166 review (tasks/T0166-graph-format-10-definitions.md Log): (1) collision check of Definitions ids only per program (data.rs:633); GLOBAL items get sets from several programs: check across all programs of a unit or carry a full key; (2) graph-export.md:330 (en/zh/ja) overstates stability: apply.sql rewrites the whole unit and PARA#n numbering renumbers later writes; reword; (3) reaches_expanded (graph.rs:153) silently overwrites duplicate Definitions lines: fail on duplicates; (4) pin same ids with a different -j and an upper layer after a one-statement edit; (5) stale "REACHES edges" wording in backend lib.rs:261, tools/ai-loop/README.md:19, drill.py:1535.
