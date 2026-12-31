---
id: T1360
title: "Micro Focus ANY LENGTH: PIC N, and the returning item of a contained program"
short: "ANY LENGTH：PIC N 参数和内含程序的 RETURNING 项"
state: todo
priority: low
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1145
depends: []
after: []
claims:
  - crates/cobaltite-semantics/src/layout.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-ir/src/length.rs
  - crates/cobaltite-ir/src/calls.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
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

Slices 5 and 7 of studies/T1145.md; RETURNING of a contained program is built (T1203, merged).

- **Rows:** ANL-072, 077, 093, 125; new rows.
- **Pages:** HRLHLHPDF403, HRLHLHPDF620S008 (ED 7.0 en)
- **Left out:** DBCS (127); Java (after T1357).
- Ground: main after delivery 308. Guide in three languages.

## Log

## Time

## Result

## Notes for others
