---
id: T1063
title: Data descriptions - forbidden forms executed
short: 数据描述：非法写法未报
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1063-295
branch: t1063-295 (on 22171cf94, uncommitted)
depends: [T0917]
claims: [crates/cobaltite-semantics (rules of data descriptions)]
progress: 0
batch: 297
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

## Time
- 2026-12-29 11:46 → 12:23 runtime-engineer (37 min), code only
- 2026-12-29 23:43 → 2026-12-30 00:02 task-investigator (study) (19 min)

## Result

## Notes for others
