---
id: T1411
title: "Micro Focus CASE: goto definition in the language server by the letters as written"
short: "Micro Focus CASE：编辑器里跳转定义不分大小写"
state: planned
updated: 2027-01-01 13:55
priority: high
size: S
estimate_h: 3
owner: -
depends: [T1393]
after: []
claims:
  - crates/cobaltite-lsp/src
  - crates/cobaltite-backend/src
  - design/
  - docs/
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- Studies/T1393.md slice 3: LSP goto (analysis.rs:281-292, projects.rs:346-350) uses the index only and only literal CALLs; after T1393 (index letters).

## Log

## Time

## Result

## Notes for others
