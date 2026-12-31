---
id: T1351
title: "Micro Focus: ALTER of an outer activation is seen in the inner one of a recursive program"
short: "Micro Focus：递归程序中 ALTER 影响到内层调用，跳错段落"
state: running
priority: high
size: L
estimate_h: 4
owner: task-investigator
worktree:
branch:
parent: T1047
depends: [T1333]
after: [T1350]
claims:
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/recursion.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-native/src/programs.rs
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Root 1 of studies/T1047.md (assumption A4): each activation begins with GO TO as written and the outer one keeps its change. Missing in run (`Loaded.altered`), LLVM (`@alt` globals, reset before every call and never restored) and Java.

- **Rows:** MUF-166, its half for programs; new rows in control-flow.tsv.
- **Pages:** lyz1742953030681 (VC 12.0 en)
- **Left out:** GO TO without ALTER: T1333 (doing, same places). The study checks what the page says of programs, not only of functions.
- Ground: main after delivery 308. Guide in three languages.

## Log

## Time

- 2027-01-01 04:51 → (open) task-investigator (study, both tasks together)

## Result

## Notes for others
