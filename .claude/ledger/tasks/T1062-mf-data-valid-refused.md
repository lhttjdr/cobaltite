---
id: T1062
title: Data descriptions - valid forms refused
short: 数据描述：合法写法被拒
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1062-295
branch: t1062-295 (on a synthetic commit of T1003 and T0917; the diff to HEAD is the task)
depends: [T0917]
claims: [crates/cobaltite-semantics (data, level 78), crates/cobaltite-ir]
progress: 45
batch: 294
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 30 rows. First: level 78 LENGTH/START OF a qualified or subscripted name, USAGE of a group with nonnumeric items, an item after a variable table, VALUE without PICTURE, level 88 of COMP-1. Also the message 'the length of X is not known' for unsupported usages (about 14 rows): it must name the usage and say not yet.

## Log
- 2026-12-29 11:25: code written, NOT COMPILED, not committed: worktree koopa-rs-t1062-295 (staged), copy ~/.cobaltite/patches/batch295/t1062.patch, on t1003-t0917-on-13602f916.patch.
  - Written, no longer defect rows: DAT-028, 031 (FLOAT-SHORT, FLOAT-LONG), 051 (nonnumeric items in a COMP or COMP-3 group), 130 (RENAMES of a level 66, from level 11), 173 (88 of COMP-1), 188 (no PICTURE, from level 12), 195 (the item after the table), 203, 206, 207, 298, 299, 303 (level 78). New rows 362 to 366. The message names the usage or clause (261 to 263, 267, 278 to 281).
  - 361 and the whole group of 195 (now 362) are unsettled, not refused by mistake: HRLHLHPDF40F has two rules for the length.
  - Left: 156 to 160 (table VALUE FROM), 152, 153 (external floating-point), 196 and 310 (Java), 252, 260 and 353 (ANY LENGTH), 067 to 070, 077 and 268 (USAGE BIT compiled and Java), 284; and the rows of program-structure.tsv. 166 and 167 (SET TO FALSE) come with T0928 and T1004.
  - On a machine: hashes.tsv, the diagram overview (Cobol.kg changed), golden full, semantics, interp, cli data_cases.

## Time
- 2026-12-29 11:26 → (open) runtime-engineer, code only
- 2026-12-29 11:12 → 11:25 runtime-engineer (13 min), code only, T1003 and T0917 corrections among it

## Result

## Notes for others
