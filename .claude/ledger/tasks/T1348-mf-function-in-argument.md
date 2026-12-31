---
id: T1348
title: "MF user functions: functions in arguments, from left to right"
short: "MF 自定义函数：函数的参数里可再写函数"
state: todo
priority: high
size: L
estimate_h: 3.5
owner: -
worktree:
branch:
parent: T1142
depends: [T1144, T1339]
after: [T1346]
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

Slice 6 of studies/T1142.md. The order is told, so there is no point. An inner activation has come back before the outer one begins: no recursion.

- **Rows:** MUF-082, 226, 227, 228, 247, 275 and 152; gate row 277 loses the form.
- **Pages:** HRLHLHCLANU045F004 (ED 7.0 en), vka1742953022502 (VC 12.0 en)
- **Left out:** Intrinsic functions around a reference: T1349. Two references side by side: T1339, T1363, T1364.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
