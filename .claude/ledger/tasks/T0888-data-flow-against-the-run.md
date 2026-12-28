---
id: T0888
title: The data flow graph is checked against what a run really reads and writes
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0888-flow-trace
branch: t0888-flow-trace
depends: []
claims: [a recorder of reads and writes in cobaltite-interp, a new test file of cobaltite-cli]
size: L
estimate_h: 5
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

The audit T0871 found 25 defects of the graph, most of them edges missing without a word. A run knows the truth for its own path:

- The interpreter can record, for tests, which statement reads and writes which bytes of which item (off by default, no cost then).
- For each program of a corpus (NIST, the test programs, testdata): each value read by a statement was written last by some statement; the static graph must have that edge (REACHES), and USES for each read and write. An edge the run shows and the graph lacks is a defect, unless `unknown` of the output tells it. Edges the graph has and the run lacks are fine: they are counted, not failed.
- Known defects are a list by cause (task T0878 to T0881); it gets shorter, and a line that no longer applies fails the test.
- Findings that are not among the 25 of tasks/T0871-audit-dataflow.md: under "## Defects" here with the smallest program.
T0878 changes uses.rs, dataflow.rs and cobaltite-graph: do not edit these.

## Time
- 2026-12-29 01:24 → (open) runtime-engineer

## Cases

## Log

## Result
