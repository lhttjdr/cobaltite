---
id: T1350
title: "Micro Focus: the index of a table in LOCAL-STORAGE or LINKAGE is shared by the activations of a recursive program"
short: "Micro Focus：递归程序中表的索引被各层共用，结果错"
state: running
priority: high
size: M
estimate_h: 3
owner: task-investigator
worktree:
branch:
parent: T1047
depends: []
after: []
claims:
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/data.rs
  - crates/cobaltite-interp/src/lib.rs
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
---

## Brief

Root 3 of studies/T1047.md (assumption A10): the counter of an index is never in the storage of one activation. Prove it with a program first. Run, compiled and Java.

- **Rows:** MUF-167, its half for programs; new rows in the table of the design.
- **Pages:** HRLHLHPDF40F (ED 7.0 en), tables 1 and 2, NOREENTRANT
- **Left out:** Functions: T1352.
- Ground: main after delivery 308. Guide in three languages.

## Log

## Time

- 2027-01-01 04:51 → (open) task-investigator (study, both tasks together)

## Result

## Notes for others
