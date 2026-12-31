---
id: T1338
title: "MF user functions: arguments from LINKAGE, FILE SECTION, EXTERNAL and GLOBAL items, and groups as parameters and arguments"
short: "MF 自定义函数：参数可取自 LINKAGE、文件记录等，也可是组项"
state: running
updated: 2027-01-01 06:01
priority: high
size: L
estimate_h: 6
owner: internal-designer
worktree: koopa-rs-t1338
branch: t1338
parent: T1143
depends: [T1144]
after: [T1339]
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

Slices 3 and 4 of studies/T1143.md, which no task had. `F (X)` is refused today when X is not in WORKING-STORAGE ("not in WORKING-STORAGE but in LINKAGE"), and any parameter which is a group. The place of an argument counts as "anywhere" already (`is_reached`, reach.rs).

- **Rows:** MUF-052 (each section, qualified names), 044 to 047, 243 (group for group, shorter parameter, group and PIC X, literal to a group, OCCURS DEPENDING ON); gate rows 280, 281 lose these forms.
- **Pages:** HRLHLHPDF620S002, S004, S005 (ED 7.0 en)
- **Left out:** Operands in LINKAGE beside the reference stay refused (T1361; for functions which only compute T1339). ANY LENGTH: T1343. An argument in LOCAL-STORAGE of the caller: say in the study whether it comes along.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log
- 2027-01-01 06:01 internal-designer: read study, points, page and code of T1339 at 897ee3514. Rule 3 of T1339 has no owners any more, so traps 2 and 6 of the study fall away (nothing of kept_links is left). Throwaway tree for trials in ~/.cobaltite/scratch-moved/t1338-design.

## Time
- 2027-01-01 05:57 → (open) internal-designer

## Result

## Notes for others
- 2026-12-31 22:26 pm: argument BY REFERENCE with OCCURS DEPENDING ON: the greatest length counts (docs/evidence/README.md#mf-argument-depending-length in evid-1231), for CALL ... AS too. Replaces the earlier decision.
- 2026-12-31 22:49 pm: LOCAL-STORAGE of the caller comes along: yes. CALL with a prototype (prototypes.rs:834) stays as it is until its page is read.
- 2026-12-31 22:51 pm: study passed. The gap through a nested function (K + WRAP (X), WRAP contains KEEP (W), STICKY-LINKAGE"2"; on main since 307) is corrected in slice a, not in 308; LOCAL-STORAGE decision 3: yes.
- 2027-01-01 01:01 pm: blocked: study passed; its design begins when T1339's has passed (same page and rules).
