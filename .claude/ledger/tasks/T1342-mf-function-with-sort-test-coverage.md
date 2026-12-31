---
id: T1342
title: "MF user functions: in a program with SORT, in DECLARATIVES, in cobaltite test and with coverage"
short: "MF 自定义函数：含 SORT 的程序、单元测试和覆盖率中可用"
state: todo
priority: high
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1143
depends: [T1144]
after: [T1341]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-native/src/coverage.rs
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

Slice 12 of studies/T1143.md and slice 4 of studies/T1144.md. Today one SORT or MERGE in the program refuses every reference in it ("in a program with SORT").

- **Rows:** MUF-141, 100, 248; gate rows 283, 284 lose the forms.
- **Pages:** HRLHLHCLANU045F004 (ED 7.0 en); coverage: ours
- **Left out:** DECLARATIVES of the function itself and MUF-142: T1355. If coverage over split conditions is larger than 1.5 h, hand it back as a task of its own.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
