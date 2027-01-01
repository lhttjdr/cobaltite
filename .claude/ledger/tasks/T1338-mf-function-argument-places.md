---
id: T1338
title: "MF user functions: arguments from LINKAGE, FILE SECTION, EXTERNAL and GLOBAL items, and groups as parameters and arguments"
short: "MF 自定义函数：参数可取自 LINKAGE、文件记录等，也可是组项"
state: running
updated: 2027-01-01 12:16
priority: high
size: L
estimate_h: 5
actual_min: 120
owner: runtime-engineer
worktree: koopa-rs-t1338
branch: t1338
parent: T1143
depends: [T1144, T1406]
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
progress: 30 (study and design of four loops)
batch: -
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Slices 3 and 4 of studies/T1143.md, which no task had. `F (X)` is refused today when X is not in WORKING-STORAGE ("not in WORKING-STORAGE but in LINKAGE"), and any parameter which is a group. The place of an argument counts as "anywhere" already (`is_reached`, reach.rs).

- **Rows:** MUF-052 (each section, qualified names), 044 to 047, 243 (group for group, shorter parameter, group and PIC X, literal to a group, OCCURS DEPENDING ON); gate rows 280, 281 lose these forms.
- **Pages:** HRLHLHPDF620S002, S004, S005 (ED 7.0 en)
- **Left out:** Operands in LINKAGE beside the reference stay refused (T1361; for functions which only compute T1339). ANY LENGTH: T1343. An argument in LOCAL-STORAGE of the caller: say in the study whether it comes along.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log
- 2027-01-01 08:06 internal-designer: P15, P16 corrected and the cut to T1406 made. The common answer is T1406 (its claims are those under "More claims" in the Result); this task needs it first.
- 2027-01-01 07:56 internal-designer: P13, P14 corrected at their source, 7e6d75225d (design/shared-storage.md, "One storage, one answer"). More code, about 2 h: 7 h in all. The sweep found besides: UNSTRING has the gap of INITIALIZE, IBM both; Java ends with COBRT163 where a contained program describes the record of a GLOBAL EXTERNAL file again (SHS-247, on main too, stays defect).
- 2027-01-01 06:57 internal-designer: design submitted, 5b3fbeeb8c. Links need nothing (rule 3 of T1339), so slices a and b are one design, 5 h of code. Found while trying: an EXTERNAL record which a contained unit describes again has another area number, and can_share says "not the same" (9 or 10 without a word); solved in is_reached, the other callers of can_share in held.rs not looked at. Found on t1339 already, not in this task: data of a class object beside a function which calls a program that enters another method by INVOKE, `OI + CALLER (ZX)`, 16 or 15 by the order (programs/ob_calls*.cbl). CALL ... AS BY CONTENT with DEPENDING ON to a JUSTIFIED parameter as long as the least length runs today and shows the first characters whatever the count is: left as it is (cj_2).
- 2027-01-01 06:01 internal-designer: read study, points, page and code of T1339 at 897ee3514. Rule 3 of T1339 has no owners any more, so traps 2 and 6 of the study fall away (nothing of kept_links is left). Throwaway tree for trials in ~/.cobaltite/scratch-moved/t1338-design.

- 2027-01-01 11:22 runtime-engineer: continuing after T1406 code submitted (cb8d256493). First run of user_function_cases on t1338s3a: places_of_arguments red only for MUF-440 ot_cd_fix, which cannot run (a program with COMMUNICATION SECTION is refused by run.communication); removed that case and named the CD item in row MUF-440. micro_focus_prototypes 47/47, ir lib 29/29. MUT control copy t1338s3actl prepared; guide en/zh/ja already in the tree.
- 2027-01-01 11:35 runtime-engineer: blocked on the pool: the rerun of user_function_cases and semantics on t1338s3a waited 18 minutes (no machine: one reserved b310speed, one without an answer), stopped. Local docs tests: docs_contents and manual_pages green; design_cases red only on SHS-246 of shared-storage.tsv, which needs the T1406 branch (1baac7ae76). Work saved in the worktree; waits for T1406's pass and a machine.

## Where it stands

- Worktree koopa-rs-t1338s3a (branch t1338s3a, base 20b3e81ea8): code, tests, guide en/zh/ja, design rows are modified uncommitted; new file apps/cobaltite-cli/tests/user_function_places.txt (122 programs; ot_cd_fix removed).
- Fixes since first run: ot_cd_fix cannot run (any program with COMMUNICATION SECTION is refused by run.communication); removed it and named the CD item in MUF-440; removed one group-parameter refusal of MUF-393 earlier.
- Run on pool before the fix: user_function_cases 45 passed, 1 failed (places_of_arguments only for ot_cd_fix); micro_focus_prototypes 47 passed; ir lib 29 passed. Rerun queued on the pool; no machine available at 11:30 (one reserved b310speed, one without an answer).
- Local docs tests: docs_contents and manual_pages pass; design_cases fails only on SHS-246 of design/cases/shared-storage.tsv, which is the T1406 row fixed in 1baac7ae76 on the T1406 branch: the branch waits for T1406's pass and rebase on it before a green commit/precheck/submit.
- Controls: control worktree koopa-rs-t1338s3actl has the MUT switches (1 to 22); runner in /tmp/t1406-runtime/t1338_controls.sh; not yet run (pool busy).

## Time
- 2027-01-01 11:15 → (open) runtime-engineer (code, slice 3a; T1406 code submitted first)
- 2027-01-01 08:01 → 2027-01-01 08:06 internal-designer (5 min, with T1406)
- 2027-01-01 07:01 → 2027-01-01 07:56 internal-designer (55 min)
- 2027-01-01 05:57 → 2027-01-01 06:57 internal-designer (60 min)

## Result
Design: `design/mf-user-functions.md#where-an-argument-lies-and-groups-slice-3a`, rows MUF-044 to 047, 052, 243, 436 to 445 (281, 393 narrowed). Self-check: selfcheck/T1338-design.tsv, matrix and logs.
Claims to add for the code: crates/cobaltite-semantics/src/prototypes.rs, prototypes/called_as.rs, crates/cobaltite-ir/src/held.rs, externals.rs, crates/cobaltite-interp/src/lib.rs and crates/cobaltite-llvm/src/emit.rs (one argument each), crates/cobaltite-interp/tests/micro_focus_prototypes.rs, docs/using/calls.md (en, zh, ja).
More claims for the common answer: crates/cobaltite-semantics/src/build.rs, uses.rs, lib.rs, tests/uses.rs; crates/cobaltite-ir/src/lib.rs, lower.rs, environment.rs, shared.rs, nested.rs, calls.rs, cics.rs, exhibit.rs, sql.rs, show.rs; crates/cobaltite-interp/src/described.rs, memory.rs; crates/cobaltite-java/src/data.rs, nest.rs, pointers.rs, sharing.rs; apps/cobaltite-cli/tests/graph_cases.rs, call_cases.txt; design/shared-storage.md and its table, docs/using/other-results.md, overlapping-operands.md (en, zh, ja), docs/ai/graph-export/README.md.
Affected: by places and groups none; by the common answer those of design/shared-storage.md#programs-which-run-today-and-change.

## Notes for others
- 2026-12-31 22:26 pm: argument BY REFERENCE with OCCURS DEPENDING ON: the greatest length counts (docs/evidence/README.md#mf-argument-depending-length in evid-1231), for CALL ... AS too. Replaces the earlier decision.
- 2026-12-31 22:49 pm: LOCAL-STORAGE of the caller comes along: yes. CALL with a prototype (prototypes.rs:834) stays as it is until its page is read.
- 2026-12-31 22:51 pm: study passed. The gap through a nested function (K + WRAP (X), WRAP contains KEEP (W), STICKY-LINKAGE"2"; on main since 307) is corrected in slice a, not in 308; LOCAL-STORAGE decision 3: yes.
- 2027-01-01 01:01 pm: blocked: study passed; its design begins when T1339's has passed (same page and rules).
