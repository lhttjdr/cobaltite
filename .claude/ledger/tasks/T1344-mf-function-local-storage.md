---
id: T1344
title: "MF user functions: a function with a LOCAL-STORAGE SECTION, not recursive"
short: "MF 自定义函数：函数内可用 LOCAL-STORAGE"
state: todo
priority: high
size: M
estimate_h: 3
owner: -
worktree:
branch:
parent: T1047
depends: [T1144, T1340]
after: [T1343]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/reach.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-native/src/programs.rs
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

First part of the functions of studies/T1047.md, which can be tested without recursion: each activation begins with the VALUEs again.

- **Rows:** MUF-085, 171, the half of 156 without recursion.
- **Pages:** HRLHLHPDF306, HRLHLHCPRO01U955 (ED 7.0 en); oph1742953037165, vuj1742953030512, wcf1742953030910 (VC 12.0 en)
- **Left out:** A function which names itself or is reached again stays refused (T1352). Items without VALUE follow T1340.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
