---
id: T1349
title: "MF user functions: in a subscript, a reference modifier and an argument of an intrinsic function"
short: "MF 自定义函数：可用在下标、部分引用和内部函数参数中"
state: todo
priority: high
size: M
estimate_h: 3
owner: -
worktree:
branch:
parent: T1143
depends: [T1144]
after: [T1348]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/conditions.rs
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

Slice 6 of studies/T1143.md, also inside a condition, which T1144 leaves out.

- **Rows:** MUF-115, 116, 117, 261, 267 and the rest of 251.
- **Pages:** HRLHLHCLANU045F004 (ED 7.0 en); xgo1742952254119, djy1776928851455 (VC 12.0 en)
- **Left out:** Subscripts of receivers: T1292. Whether LENGTH activates its argument: page to be looked for in the study.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
