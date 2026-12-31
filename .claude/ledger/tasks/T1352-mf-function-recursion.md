---
id: T1352
title: "MF user functions: recursion, in run and compiled programs"
short: "MF 自定义函数：递归（运行+编译）"
state: todo
priority: high
size: L
estimate_h: 5.5
owner: -
worktree:
branch:
parent: T1047
depends: [T1339, T1344, T1350, T1351]
after: [T1349]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-ir/src/objects.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-runtime/src/programs.rs
  - crates/cobaltite-runtime/src/performs.rs
  - docs/evidence/micro-focus.md
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-native/src/programs.rs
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

The rest of studies/T1047.md, whose study passed (rows and evidence in its section 2, points in selfcheck/T1047-points.md): copies and results of each activation (assumption A3: `for_the_call` for both temporaries), `cbl_activates` with the checks of a program called again, depth of at least 10000. An operand in LINKAGE beside the reference of a function to itself (N * F (N - 1)) is refused by MUF-278 unless T1339 opens it: check with the example. Rebase the study on main and strike what T1340, T1344, T1350 and T1351 did; do not write it anew.

- **Rows:** MUF-084, 091, 103, 104, 150, 151 (after T1339), 153 to 156, 158, 160 to 163, 165 to 169, 172.
- **Pages:** laz1742952179288, lyz1742953030681 (VC 12.0 en); HRLHLHPDF907 (ED 7.0 en); HRLHLHPDFC06 (VC 11.0 ja)
- **Left out:** Java: T1294. Prototypes: T1048. MUF-159: T1354. MUF-164: T1353. MUF-170 (RECURSECHECK) needs a browser search first: WBS-GAP-27.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

## Time

## Result

## Notes for others
