---
id: T1063
title: Data descriptions - forbidden forms executed
short: 数据描述：非法写法未报
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1063-slice1
branch: t1063-slice1
depends: [T0917]
claims: [crates/cobaltite-semantics (rules of data descriptions)]
progress: 30
batch: 298
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 45 rows executed without a word. Worst: MOVE to a CONSTANT, REDEFINES past other storage, level 78 LENGTH OF an incomplete group or a later name. Errors of check and run where the page forbids them, per release; docs say who is affected.

## Log
- 2026-12-30 PM: decided on studies/T1063.md: this task is slice 1 (CONSTANT, REDEFINES past other storage, level 78 LENGTH OF, and the constant used before its level 78 entry, found.md N2). 2: refuse. 3: CONSTANT BY REFERENCE a registered point, after the web search. 4: refuse unless a page allows it. Slices 2 to 5 are T1158, STR rows T1159, the panic T1157.

- 12:23 Stopped by order of the coordinator (written work goes to main first). Nothing is committed. The work is uncommitted in the worktree, on 22171cf94, and saved as ~/.cobaltite/patches/t1063-wip/t1063-uncommitted-on-22171cf94.patch.
  - Written, never compiled: crates/cobaltite-semantics/src/forbidden.rs with its calls, 6 new ids of check, about 45 rows of data-descriptions.tsv and data_cases.txt set to refused or ok, 26 new rows DAT-400 to DAT-428, GIV-074.
  - Missing: tests/forbidden.rs of cobaltite-semantics; design/data-descriptions.md; compatibility pages; docs/dialects/typedef.md (VALUE beside TYPEDEF is forbidden in every version); docs/evidence/micro-focus.md; a guide page (en, zh, ja).
  - When resumed: put it on bc23307db or later. DAT-361 and DAT-362 changed there.

- 2026-12-30 00:02 task-investigator: study written, studies/T1063.md. 64 DAT rows and 31 STR rows; cut and decisions in its sections 5 and 9. No code; the worktree is unchanged.

- 2026-12-30 01:06 internal-designer: design of slice 1 written, commit 874c79ee0 in t1063-slice1 (design files, reference lists). design/data-descriptions.md, section "Constants, REDEFINES and names of level 78 which the pages forbid"; 89 rows DAT-480 to 579; programs and today's marks in design/probes/data-forbidden/cases.txt.
  - Run, Java, check and graph were tried with target/debug/cobaltite of 12-29 23:43. Compiled was NOT: libcobaltite_native.a beside it is of 12-28 and does not fit (cbl_called_again is missing). The rows have `read`.
  - Corrections to the study: varying_strings_of_pro_cobol is analysed as IBM and not affected; operands_which_share_storage_... does not turn red.
  - Beyond the decisions: no VALUE is asked for with EXTERNAL (HRLHLHPDF409); two levels of OCCURS under CONSTANT are refused (bfc1742953038379).
  - Not settled, run as today: DAT-576 (pointer to a CONSTANT), DAT-486 (group TYPEDEF with CONSTANT), DAT-518 (record between two of LINKAGE). Not done: DAT-506 (REENTRANT"2").
  - Web search, for a researcher (Micro Focus): (1) may SET ADDRESS OF a CONSTANT linkage item TO ... be written, and may a CONSTANT be changed through a pointer set to its address? (2) REDEFINES at level 01 in the LINKAGE SECTION with another 01 between: valid? (3) TYPEDEF with CONSTANT on a group: is an item of the type constant? (4) any page or example with REDEFINES at level 01 and another record between.
  - The five message pages are in reference/ of the main checkout and in the S3 backup.

## Time
- 2026-12-29 11:46 → 12:23 runtime-engineer (37 min), code only
- 2026-12-29 23:43 → 2026-12-30 00:02 task-investigator (study) (19 min)
- 2026-12-30 00:26 → 01:06 internal-designer (design), with a pause

## Result

Design: design/data-descriptions.md in t1063-slice1 (874c79ee0).

## Notes for others
