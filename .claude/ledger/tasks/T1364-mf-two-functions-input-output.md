---
id: T1364
title: "MF user functions: two functions in one expression with input or output"
short: "MF 自定义函数：同句两个有输入输出的函数"
state: todo
priority: low
size: L
estimate_h: 3.5
owner: -
worktree:
branch:
parent: T1142
depends: [T1363, T1355]
after: []
claims:
  - crates/cobaltite-runtime/src/beside.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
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

Slice 10 of studies/T1142.md: stops before the second input or output on the same thing.

- **Rows:** MUF-231, 252, 253, 255, 289.
- **Pages:** HRLHLHCLANU045F004 (ED 7.0 en)
- **Left out:** Everything of T1363.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
