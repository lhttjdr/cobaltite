---
id: T1362
title: "MF user functions: RETURN-CODE in and after a function"
short: "MF 自定义函数：函数内外的 RETURN-CODE"
state: todo
priority: medium
size: L
estimate_h: 3.5
owner: -
worktree:
branch:
parent: T1142
depends: [T1144]
after: [T1361]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/undefined.rs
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

Slice 2 of studies/T1142.md. The register set in F and equal, or overwritten afterwards, runs; else it stops at the look. **The browser search for the points comes before the code.**

- **Rows:** MUF-079, 112, 114, 236, 276, 054; row 293 (RT) is then free for T1293.
- **Pages:** mki1742952461633 (VC 12.0 en), HRLHLHPDF907 (ED 7.0 en)
- **Left out:** Size and type of the register.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
