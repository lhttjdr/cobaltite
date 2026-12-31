---
id: T1355
title: "MF user functions: ACCEPT, STOP RUN n, CANCEL, DISPLAY UPON, GLOBAL items and DECLARATIVES in a function"
short: "MF 自定义函数：函数内可用 ACCEPT、CANCEL、STOP RUN n 等"
state: todo
priority: low
size: L
estimate_h: 4
owner: -
worktree:
branch:
parent: T1142
depends: [T1144, T1354]
after: []
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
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

What the gate of the statements of a function still names and no slice has (section 5 of studies/T1142.md). ACCEPT FROM DATE and TIME first.

- **Rows:** The rest of MUF-274, CANCEL of 353, 142.
- **Pages:** HRLHLHPDF907 (ED 7.0 en); xuk1742952401634, qki1742952401931 (VC 12.0 en)
- **Left out:** Pointers, ADDRESS OF, object references, EXEC SQL and EXEC CICS in a function: listed as not planned in the design. RETURN-CODE: T1362.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
