---
id: T1354
title: "MF user functions: files and EXTERNAL items in a function"
short: "MF 自定义函数：函数内可用文件和 EXTERNAL 项"
state: todo
priority: high
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1142
depends: [T1144, T1339]
after: [T1353]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/reach.rs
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

Slices 3 and 8 of studies/T1142.md. Files stay open from one activation to the next. For EXTERNAL items the study said "after slice 4"; the reach of functions which can CALL (slice 1b) already refuses an EXTERNAL neighbour, so the same answer should do: the first thing to prove.

- **Rows:** MUF-075, 143, 077, 145 (graph); 159 with T1352, whoever is second. Row 293 (XT) is then free for T1293.
- **Pages:** wcf1742953030910, vuj1742953030512 (VC 12.0 en); HRLHLHCPRO01U955 (ED 7.0 en)
- **Left out:** Two functions beside each other (258: T1363); EXTERNAL files, DECLARATIVES, SORT in the function.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
