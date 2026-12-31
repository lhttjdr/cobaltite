---
id: T1345
title: "MF user functions: as sender in STRING, UNSTRING, INSPECT and WRITE, REWRITE, RELEASE FROM"
short: "MF 自定义函数：可用在 STRING、UNSTRING、INSPECT、WRITE FROM 中"
state: todo
priority: high
size: M
estimate_h: 3
owner: -
worktree:
branch:
parent: T1143
depends: [T1144]
after: [T1344]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/statements.rs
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

Slice 5 of studies/T1143.md without its two points. One activation for each place, in front of the statement.

- **Rows:** MUF-120, 121, 123; gate row 283 loses the forms.
- **Pages:** bwn1767610611286, yco1742953054765, eor1742953045181, kpr1742953052788 (VC 12.0 en)
- **Left out:** MUF-268, 288 (order against the subscript of a receiver): refused, T1361.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
