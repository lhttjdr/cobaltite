---
id: T1347
title: "MF user functions: call edges, data flow, find callers and lint"
short: "MF 自定义函数：调用关系、数据流和 lint 可见"
state: todo
priority: high
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1143
depends: [T1144, T1268]
after: []
claims:
  - crates/cobaltite-graph/src/calls.rs
  - crates/cobaltite-graph/src/data.rs
  - crates/cobaltite-graph/src/again.rs
  - crates/cobaltite-semantics/src/uses.rs
  - crates/cobaltite-semantics/src/calls.rs
  - crates/cobaltite-lint/src/rules
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
  - docs/ai/graph-export/
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 11 of studies/T1143.md: edges CALLS with via "function", callers and callees, parameters read and written, result written; lint: a function which nothing refers to.

- **Rows:** MUF-097, 098, 099, 144, 173, 286; 285 ends; the lint half of 057.
- **Pages:** ours; vuj1742953030512 (VC 12.0 en) for 173
- **Left out:** 145 (EXTERNAL) with T1354, 146 (reason evaluation-order) with T1361, 221 and 222 with T1048. No run is needed, so it can go in parallel to the others except for the gate file. T1268 (review) has the same files of the graph.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
