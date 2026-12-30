---
id: T1195
title: "Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK"
short: "Micro Focus：语句之间的 $SET 被拒绝"
state: running
priority: high
size: M
estimate_h: 5
depends: [T1149, T1150]
claims: []
branch: t1193-forms
worktree: ../koopa-rs-t1193-forms
batch: 304
progress: 30
updated: 2026-12-30 19:26
---

## Brief

studies/found-2026-12-30.md section 2, No. 9.

## Log
- 2026-12-30 18:41 task-investigator: Study written: 52 directives with any, 9 not by place. REMAINDER and RETRYLOCK by the page, SWITCH-TYPE with a decision; 4 slices, 5 h. studies/T1195.md, selfcheck/T1195-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.

## Affected

- A late directive which has to stand first and changes nothing ran without a word and stops now (list and message in `selfcheck/T1195-guide.md`). What to do: move the line before IDENTIFICATION DIVISION, or take it out.
- One of 19 directives which cannot be in `$SET`: `check` has a remark, `lint` a warning, so its status is 1. What to do: take it out, or `--directives`.
- `--dialect MF:SX-2.0` to `MF:SX-5.0`: DIVIDE with REMAINDER by "2" where no directive says otherwise: -7 by 2 gives -1, before -13. What to do for the old value: `$SET REMAINDER"1"` on the first line. REMAINDER behind the first line stops there.
- REMAINDER, RETRYLOCK and SWITCH-TYPE behind a statement, refused today, run.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
