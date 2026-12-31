---
id: T1341
title: "MF user functions: P (1:N), a longer redefinition and an unchecked table on a parameter; two parameters with one storage"
short: "MF 自定义函数：函数内可写 P (1:N)，参数可带更长的重定义"
state: todo
priority: high
size: M
estimate_h: 3
owner: -
worktree:
branch:
parent: T1142
depends: [T1144]
after: [T1339]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/reach.rs
  - crates/cobaltite-ir/src/operands.rs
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

The gate refuses the whole function when a part or a table on its parameter can go beyond it, also if nothing stands beside the reference. Take the function; what it reaches is then the level 01 of the argument, and a neighbour there is refused with the words of MUF-278.

- **Rows:** MUF-290, 299, 294, 295 (point UCA067, as for CALL), 353 (the part P (1:N)); 291, 292 and 300 only as "neighbour refused".
- **Pages:** HRLHLHEXAM04 (ED 2.1 en), HRLHLHDPF602 (ED 7.0 en), HRCDRHCDIR1I (VC 11.0 ja), rxe1765796229471 (VC 12.0 en)
- **Left out:** The comparison in the run (291, 300: T1361); the receiver evaluated afterwards (292: T1346).
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
