---
id: T1340
title: "Micro Focus: an item of LOCAL-STORAGE without VALUE is shown as blanks without a word"
short: "Micro Focus：LOCAL-STORAGE 项未赋值就使用时悄悄当成空格"
state: doing
updated: 2026-12-31 21:55
priority: high
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1047
depends: []
after: [T1228]
claims:
  - crates/cobaltite-runtime/src/undefined.rs
  - crates/cobaltite-native/src/undefined.rs
  - crates/cobaltite-ir/src/undefined.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/
  - crates/cobaltite-rules/unspecified/
  - docs/unspecified-inventory.tsv
  - docs/unspecified-behaviour.md
  - docs/zh/unspecified-behaviour.md
  - docs/ja/unspecified-behaviour.md
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Root 2 of studies/T1047.md (assumption A9), for programs; no function is needed. The value is "undefined" by the page; `run` and Java print blanks and end with 0. The marks exist; a new point is needed. **UCA083 is taken on main, the next free code is to be looked up.** Run, compiled and Java. Programs which run today stop by default: Affected and the guide are the larger part.

- **Rows:** MUF-157 and rows for programs (table chosen by the design).
- **Pages:** HRLHLHPDF306, HRLHLHCPRO01U052 (ED 7.0 en); hii1742953030835, oph1742953037165 (VC 12.0 en)
- **Left out:** LOCAL-STORAGE in a function: T1344. T1228 and T1273 (doing) work on marks: the study says who goes first. Other dialects with LOCAL-STORAGE: told, not built, unless the same place decides it. Confirm the trial with a current binary first.
- Ground: main after delivery 308. Guide in three languages.

## Log

## Time

## Result

## Notes for others
