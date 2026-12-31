---
id: T1356
title: "Micro Focus ANY LENGTH: what the pages forbid is told by check; lint and graph"
short: "ANY LENGTH：check 直接报告手册禁止的写法"
state: todo
priority: medium
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1145
depends: [T1144]
after: []
claims:
  - crates/cobaltite-semantics/src/layout.rs
  - crates/cobaltite-semantics/src/lib.rs
  - crates/cobaltite-graph/src/data.rs
  - crates/cobaltite-lint/src/rules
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

Slices 4 and 8 of studies/T1145.md. Errors of the source in plain check: level 05 and 77, group, X(5), WORKING-STORAGE, other clauses, REDEFINES of it, BY VALUE, passed on by CALL. The graph tells the length as unknown.

- **Rows:** ANL-070, 071, 073 to 076, 080 to 084, 090 to 097, 131, 132, 136; DAT-261 to 263 and 352 as far as open.
- **Pages:** HRLHLHPDF402, 403, 40K, 804 (ED 7.0 en); klp1765795382041 (VC 12.0 en)
- **Left out:** A COPY which is not found in the entry.
- Ground: main after delivery 308. Guide in three languages.

## Log

## Time

## Result

## Notes for others
