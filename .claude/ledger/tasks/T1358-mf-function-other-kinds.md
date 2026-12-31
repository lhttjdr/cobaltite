---
id: T1358
title: "MF user functions: edited, national, SIGN, JUSTIFIED, COMP-1 and COMP-2 parameters and results"
short: "MF 自定义函数：编辑型、国别型、浮点等参数和结果"
state: todo
priority: low
size: L
estimate_h: 3.5
owner: -
worktree:
branch:
parent: T1143
depends: [T1144, T1338]
after: [T1355]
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

Slice 10 of studies/T1143.md.

- **Rows:** MUF-039, 043, 067, 125, 135 to 138; gate rows 281, 282 lose the forms.
- **Pages:** HRLHLHPDF620S004, S005, HRLHLHDPF602, HRLHLHCLANU045F004 (ED 7.0 en); fnn1742953049945 (VC 12.0 en)
- **Left out:** Boolean, index, pointer and object reference: refused by name.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
