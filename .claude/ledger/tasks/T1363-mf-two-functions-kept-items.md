---
id: T1363
title: "MF user functions: two functions in one expression which keep or share items"
short: "MF 自定义函数：同句两个会保存数据的函数"
state: todo
priority: low
size: L
estimate_h: 3.5
owner: -
worktree:
branch:
parent: T1142
depends: [T1348, T1354, T1361]
after: [T1362]
claims:
  - crates/cobaltite-semantics/src/uses.rs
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

Slice 9 of studies/T1142.md: what a unit keeps. **The browser search for the points comes before the code.**

- **Rows:** MUF-229, 230, 254, 256, 257, 258; 239 for this point.
- **Pages:** HRLHLHCLANU045F004 (ED 7.0 en), ifj1742953045882 (VC 12.0 en)
- **Left out:** Input and output: T1364.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
