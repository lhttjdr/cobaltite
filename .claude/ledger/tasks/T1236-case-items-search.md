---
id: T1236
title: "Micro Focus CASE: names in items (slice 3); find, export, language server, SCP003, SCP004 (slice 4)"
short: "Micro Focus CASE：变量里的程序名与查找命令"
state: running
priority: high
size: L
estimate_h: 6
depends: [T1149, T1223]
branch: t1236-names
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:32
---

## Brief

Slices 3 and 4 of studies/T1149.md; the note at the end of tasks T1149.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:32 task-investigator (20 min, both studies T1223 and T1236 together)

## Log

- 2026-12-30 18:32 task-investigator: study handed over: studies/T1236.md, selfcheck/T1236-matrix.tsv, selfcheck/T1236-points.md. matrix 120 lines. New: MOVE to a part of an item gives a wrong certain name in every dialect (check status 1 for a valid program). Estimate 6 h, not 3.

- 2026-12-30 18:53 feasibility-checker: study passed (section 9); slices 0 and 1 designed, commit 7d0a89ef3 in t1236-names; docs tests green; handed to the design review.

## Design (2026-12-30; worktree koopa-rs-t1236-names)

Page `design/names-in-items.md`, rows CALLS-1600 to 1645, GRF-137 to 141. Product code: none yet.

| Commit | What | Rows |
| --- | --- | --- |
| slice 0, alone, at once | `leaf_values` in `semantics/src/calls.rs`; `part` and `is_within` of `texts.rs` become `pub(crate)`. Nothing else | 1600 to 1621, GRF-137 (1622 stays a defect) |
| slice 1 | names keep their letters, `Asked::of`, pairs; graph summary, FORMAT + 1; with it CALLS-1422 and GRF-118 become ok | 1630 to 1645, GRF-138 to 141 (1643 stays a defect) |
| slice 2, not designed | SCP003, SCP004 ask the linker | |
| slice 3, not designed; D1, D2 decided | index, `find` (any letters), `export` (letters in call-graph.csv only where names collide) | |
| slice 4, not designed | language server | |

**Affected.** No program runs differently.
- Slice 0, every dialect: `check` and `lint` lose a false `check.calls.size` (status 1 becomes 0); a true one can come (`MOVE SPACE TO I (4:1)`); the remark CAL001 comes for a part whose place or order is not known (status stays 0); `CALLS` edges and `known` follow. Guide: `docs/using/lint.md` at CAL001, a sentence and an example: "A MOVE to a part of the item, `MOVE "B" TO I (4:1)`, changes these bytes of the name. With numbers in the part, one value before and one such MOVE, check knows both names; else it tells CAL001."
- Slice 1, only Micro Focus with CASE, and a name in small letters in a table in every dialect: program-names.md table, two rows: "`CASE`, and a `CALL` of an item with the name in other letters | check and lint | arguments compared, which could make the command fail | nothing is told | Nothing"; "`CASE`, an item with `"sub"` and `"SUB"`, or a name in small letters in a table | nothing was told | compared with each program, which can be an error | Correct the arguments". The line "Not yet: a name in an item" goes; GnuCOBOL and LONGMIXED stay in it. An older base layer is refused.
