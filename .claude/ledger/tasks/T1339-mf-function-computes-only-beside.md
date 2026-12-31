---
id: T1339
title: "MF user functions: a function which only computes, beside operands, receivers and other functions"
short: "MF 自定义函数：纯计算函数可与同一数据项或另一函数同句使用"
state: doing
updated: 2026-12-31 21:55
priority: high
size: M
estimate_h: 3
owner: -
worktree: koopa-rs-t1339
branch: t1339
parent: T1144
depends: [T1144]
after: [T1338]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/conditions.rs
  - crates/cobaltite-ir/src/reach.rs
  - crates/cobaltite-ir/src/statements.rs
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
  - docs/using/other-results.md
  - docs/zh/using/other-results.md
  - docs/ja/using/other-results.md
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Named limit of T1144 (MUF-277, 278, 279). `COMPUTE Z = X + ADDUP (X Y)`, `ADD ADDUP (X Y) TO X`, `MOVE F (I) TO T (I)` and `F (1) + F (2)` are refused although a function with `computes_only` changes nothing but its result, so that no order can be seen. T1144 built `computes_only` and prepare/emit for several activations; ask it in `check_beside`, `check_receiver_beside` and `one_in_each_unit`.

- **Rows:** New rows (range in row-ids.md); MUF-277, 278, 279 lose the form. The rows of points (081, 229, 231) stay as they are.
- **Pages:** vka1742953022502, ifj1742953045882 (VC 12.0 en)
- **Left out:** Functions which store into WORKING-STORAGE, show a line or CALL (T1346, T1361, T1363, T1364). One function in the argument of another: T1348. To prove first: an operand in LINKAGE, and an error inside the function (known limit of T1144). Remove the second half of the line in found.md when merged.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

- 2026-12-31 23:02 Model of the three rules (`rule.py`), each statement run in every order: 240000 programs, no accepted one differs; with one condition left out it finds some, for each of the six.
- 2026-12-31 23:11 Found beside the study: with STICKY-LINKAGE"2" the link itself is storage. `PUREF (X) + PUREF (Y K2)` depends on the order though both only compute, and so do links read or written by a function inside a function, or by a program which is called. Rule 3 of the design. Runs today without a word: `K + VIAB (X)` 106 (other order 105), `K + CALLER (X)` 7 (6).
- 2026-12-31 23:19 internal-designer: design committed (22b226fc14); base t1144-sticky (6c8240be46), which is batch308 and the STICKY rule. Programs, generator, scripts: `~/.cobaltite/scratch-moved/T1339/`; logs `selfcheck/T1339-logs/`.

## Time

- 2026-12-31 22:49 → (open) internal-designer

## Result

## Notes for others
