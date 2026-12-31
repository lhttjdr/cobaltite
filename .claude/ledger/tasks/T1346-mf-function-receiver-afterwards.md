---
id: T1346
title: "MF user functions: the receiver takes its value and place after the function; ON SIZE ERROR"
short: "MF 自定义函数：接收项在函数之后取值；可写 ON SIZE ERROR"
state: todo
priority: high
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1142
depends: [T1144, T1339]
after: [T1345]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/statements.rs
  - crates/cobaltite-ir/src/held.rs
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

Slices 5 and 7 of studies/T1142.md. MOVE F (I) TO T (I), ADD F (X) TO X and the modifier behind a reference: function first, then the place and value of the receiver. ON SIZE ERROR and NOT ON SIZE ERROR around a reference.

- **Rows:** MUF-131, 132, 133, 260, 246, 240, 264; 292 after T1341; gate rows 278, 279, 283 lose the forms.
- **Pages:** aik1742952402134, uuc1742953047803, ipv1742952255825, zov1742953022595 (VC 12.0 en); HRLHLHCLANU045F005 (ED 7.0 en)
- **Left out:** A function in the subscript of a receiver: T1292. Both need the turns of receivers of evaluate-when.md: whoever is second builds on the first.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
