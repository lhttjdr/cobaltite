---
id: T1343
title: "MF user functions: a parameter with ANY LENGTH"
short: "MF 自定义函数：参数可写 ANY LENGTH"
state: todo
priority: high
size: M
estimate_h: 3
owner: -
worktree:
branch:
parent: T1145
depends: [T1144]
after: [T1342]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
  - design/mf-any-length.md
  - design/cases/mf-any-length.tsv
  - docs/using/any-length.md
  - docs/zh/using/any-length.md
  - docs/ja/using/any-length.md
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 2 of studies/T1145.md. The length passed with an argument is built (T1145, merged); here for `End::Activate`, by reference and by content.

- **Rows:** MUF-062 (ANY LENGTH only), ANL-126 and new ANL rows; F (P) from one ANY LENGTH item to another runs, to a parameter of fixed length is refused.
- **Pages:** HRLHLHPDF403, 620S004, 620S005 (ED 7.0 en); kdc1742952402934 (VC 12.0 en)
- **Left out:** The returning item with ANY LENGTH (forbidden in a function: refused, with the page); Java; PIC N (T1360).
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
