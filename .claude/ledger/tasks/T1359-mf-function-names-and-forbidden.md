---
id: T1359
title: "MF user functions: names and REPOSITORY; what the pages forbid is an error with its page"
short: "MF 自定义函数：REPOSITORY 各写法；手册禁止的写法给出依据"
state: todo
priority: medium
size: L
estimate_h: 4.5
owner: -
worktree:
branch:
parent: T1143
depends: [T1144]
after: [T1358]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-semantics/src/build.rs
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

Slices 9 and 13 of studies/T1143.md. Valid first: the same entry twice, INTRINSIC, AS in FUNCTION-ID, ENTRY-NAME, the directive REPOSITORY. Then "not yet" becomes an error where a page forbids. Decide with it the line of found.md on PERFORM FUNCTION INTEGER (2.5) TIMES.

- **Rows:** MUF-009, 014, 017, 018, 019, 060, 087, 265, 266; 092, 118, 122, 124, 126, 127, 128, 242, 262, 263.
- **Pages:** HRLHLHPDF206, HRLHLHPDFX08, HRLHLHPDF101, HRLHLHPDF804 (ED 7.0 en); xgo1742952254119 (VC 12.0 en)
- **Left out:** 086 and AS in REPOSITORY: T1048. The points 016 and 244 stay refused until the browser search.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
