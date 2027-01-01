---
id: T1340
title: "Micro Focus: an item of LOCAL-STORAGE without VALUE is shown as blanks without a word"
short: "Micro Focus：LOCAL-STORAGE 项未赋值就使用时悄悄当成空格"
state: running
updated: 2027-01-01 10:16
priority: high
size: L
estimate_h: 4
owner: internal-designer
worktree: koopa-rs-t1340
branch:
parent: T1047
depends: [T1228]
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
sprint: 2027-01-01
---

## Brief

Root 2 of studies/T1047.md (assumption A9), for programs; no function is needed. The value is "undefined" by the page; `run` and Java print blanks and end with 0. The marks exist; a new point is needed. **UCA083 is taken on main, the next free code is to be looked up.** Run, compiled and Java. Programs which run today stop by default: Affected and the guide are the larger part.

- **Rows:** MUF-157 and rows for programs (table chosen by the design).
- **Pages:** HRLHLHPDF306, HRLHLHCPRO01U052 (ED 7.0 en); hii1742953030835, oph1742953037165 (VC 12.0 en)
- **Left out:** LOCAL-STORAGE in a function: T1344. T1228 and T1273 (doing) work on marks: the study says who goes first. Other dialects with LOCAL-STORAGE: told, not built, unless the same place decides it. Confirm the trial with a current binary first.
- Ground: main after delivery 308. Guide in three languages.

## Log

- 2027-01-01 03:51 pm: study passed for a first slice of 4 h. D1 turned round: go on and be told (as P16 of T1228), no refusal; UDT080 and D3 go. Slice: MF, run and compiled, LOCAL-STORAGE bytes without VALUE marked at each activation; Java not yet; no methods. The design measures the run time (308 was held up by 6 to 14 %). Java, methods and DAT002/DAT003 for groups: later, only if wanted

- 2026-12-31 22:08 task-investigator: study written, `studies/T1340.md`; trials confirmed on the binary of 12-31 21:52 (run, Java); compiled not tried; no web search (no browser). New estimate 15 h in four slices, not 4 h.
- 2027-01-01 03:51 feasibility-checker: study checked (studies/T1340.md, Checked; points written): PASS for slice 1 (3-4 h after T1228: MF programs, run and compiled, warning run.data.undefined-bytes, bytes unchanged) if D1 becomes a warning; with refuse no 4 h slice. Zoned/packed already stop today; DAT003 already tells direct uses. PM to decide D1.

## Time

- 2026-12-31 21:53 → 2026-12-31 22:08 task-investigator (study)

## Result

## Notes for others
- 2026-12-31 22:08 pm: blocked: waits for T1228 (marks which statements lose today; without it they would be silent blanks here). Decisions on the study: D1 refuse by default, as the other points of undefined values, code UDT080; D2 CALL BY REFERENCE of an unset item passes, the exact check is T1184's; D3, D4 as the existing points do; D5 no order may make Java refuse programs which run there today. To be cut into four tasks after T1228's study; the web search comes before the point is registered.
