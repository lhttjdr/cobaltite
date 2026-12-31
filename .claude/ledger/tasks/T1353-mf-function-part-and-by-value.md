---
id: T1353
title: "MF user functions: a part as argument, more arguments than parameters, BY VALUE"
short: "MF 自定义函数：参数可写 X (2:3)，可用 BY VALUE"
state: todo
priority: high
size: L
estimate_h: 4.5
owner: -
worktree:
branch:
parent: T1143
depends: [T1144, T1338]
after: [T1352]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Slices 7 and 8 of studies/T1143.md. The part comes first; BY VALUE can be handed back alone if it grows.

- **Rows:** MUF-050, 051, 023, 057 (run), 055, 105, 106, 107, 164; 056 stays refused as a point.
- **Pages:** HRLHLHPDF620S001, S004, S005, HRLHLHDPF602 (ED 7.0 en)
- **Left out:** 054 (RETURN-CODE): T1362. The point of 056 is registered only after the browser search.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
