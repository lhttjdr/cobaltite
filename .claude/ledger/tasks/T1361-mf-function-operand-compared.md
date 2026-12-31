---
id: T1361
title: "MF user functions: an operand which the function can reach is compared in the run"
short: "MF 自定义函数：函数可能改到旁边的数据项时，运行时比较"
state: todo
priority: medium
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1142
depends: [T1144, T1338, T1339, T1341]
after: [T1359]
claims:
  - crates/cobaltite-runtime/src/beside.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/held.rs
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

Slice 4 of studies/T1142.md: equal bytes run on, others stop with the point. **The browser search for the points comes before the code.**

- **Rows:** MUF-081, 232, 233, 245, 259, 291, 300, 268, 288, 146 (graph); 239 for this point.
- **Pages:** ifj1742953045882, vka1742953022502 (VC 12.0 en); HRLHLHEXAM04 (ED 2.1 en)
- **Left out:** The points in EVALUATE: T1293.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
